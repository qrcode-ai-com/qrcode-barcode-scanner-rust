// What the scanner page shows around a scan, checked through Playwright: the picture with its
// outlines, the row a result leaves of the drop zone, the three modes, copying, and the layout in
// every language of the package. test/chromium.mjs runs all of it in the installed extension;
// test/engine-page.mjs runs the picture checks in Firefox's and Safari's engines.
import { readFileSync } from 'node:fs';
import { check, finished, readState, ready, same } from './page-contract.mjs';

/** The outlines on the picture, as the numbers of their paths, with the size they are drawn in. */
const outlines = (page) => page.evaluate(() => {
  const [svg, image] = ['outlines', 'preview'].map((id) => document.getElementById(id));
  const [a, b] = [svg, image].map((element) => element.getBoundingClientRect());
  return {
    size: [image.naturalWidth, image.naturalHeight],
    viewBox: svg.getAttribute('viewBox'),
    onPicture: Math.abs(a.x - b.x) + Math.abs(a.y - b.y) + Math.abs(a.width - b.width)
      + Math.abs(a.height - b.height) < 2 && b.width > 40 && b.height > 40,
    shapes: [...svg.querySelectorAll('g')].map((shape) => ({
      index: Number(shape.dataset.index),
      points: shape.querySelector('.line').getAttribute('d').match(/-?[\d.]+ -?[\d.]+/g)
        .map((point) => point.split(' ').map(Number)),
    })),
  };
});

const box = (points) => {
  const [xs, ys] = [0, 1].map((axis) => points.map((point) => point[axis]));
  return [Math.min(...xs), Math.min(...ys), Math.max(...xs), Math.max(...ys)];
};

/** Scan one picture file, given by path or as Playwright's { name, mimeType, buffer }. */
export async function scanFile(page, file) {
  const before = (await readState(page)).scan;
  await page.setInputFiles('#file', file);
  const seen = await finished(page, before);
  // The outlines follow the report once the browser has decoded the picture.
  if (seen.state === 'result') {
    await page.waitForFunction(() => document.querySelector('#outlines g'), undefined,
      { timeout: 30000 });
  }
  return seen;
}

/** The fixture as eight JPEG files, each stored turned one way and marked with its orientation. */
const turned = (page, base64) => page.evaluate(async (data) => {
  const source = await createImageBitmap(await (await fetch(`data:image/png;base64,${data}`)).blob());
  const { width: w, height: h } = source;
  // From the upright picture to the stored one, as canvas transforms.
  const transforms = [[1, 0, 0, 1, 0, 0], [-1, 0, 0, 1, w, 0], [-1, 0, 0, -1, w, h],
    [1, 0, 0, -1, 0, h], [0, 1, 1, 0, 0, 0], [0, -1, 1, 0, 0, w], [0, -1, -1, 0, h, w],
    [0, 1, -1, 0, h, 0]];
  const files = [];
  for (const [index, transform] of transforms.entries()) {
    const canvas = document.createElement('canvas');
    [canvas.width, canvas.height] = index < 4 ? [w, h] : [h, w];
    const context = canvas.getContext('2d');
    context.setTransform(...transform);
    context.drawImage(source, 0, 0);
    const blob = await new Promise((done) => { canvas.toBlob(done, 'image/jpeg', 0.95); });
    const jpeg = new Uint8Array(await blob.arrayBuffer());
    const exif = [0xFF, 0xE1, 0, 34, 0x45, 0x78, 0x69, 0x66, 0, 0, 0x4D, 0x4D, 0, 42, 0, 0, 0, 8,
      0, 1, 0x01, 0x12, 0, 3, 0, 0, 0, 1, 0, index + 1, 0, 0, 0, 0, 0, 0];
    const bytes = new Uint8Array(jpeg.length + exif.length);
    bytes.set(jpeg.subarray(0, 2));
    bytes.set(exif, 2);
    bytes.set(jpeg.subarray(2), 2 + exif.length);
    files.push(btoa(bytes.reduce((text, byte) => text + String.fromCharCode(byte), '')));
  }
  return files;
}, base64);

/**
 * The mean difference, 0 to 255, between the picture the page shows and the upright fixture. Each
 * picture is averaged over 24 x 24 squares: shrinking it in one step keeps a few pixels only, and
 * which ones differs from one computer to another.
 */
const difference = (page, base64) => page.evaluate(async (data) => {
  const upright = await createImageBitmap(
    await (await fetch(`data:image/png;base64,${data}`)).blob());
  const [cells, side] = [24, 768];
  const means = [document.getElementById('preview'), upright].map((image) => {
    const canvas = document.createElement('canvas');
    [canvas.width, canvas.height] = [side, side];
    const context = canvas.getContext('2d', { willReadFrequently: true });
    context.drawImage(image, 0, 0, side, side);
    const pixels = context.getImageData(0, 0, side, side).data;
    const sums = new Float64Array(cells * cells * 3);
    for (let at = 0; at < pixels.length; at += 4) {
      const [x, y] = [(at / 4) % side, Math.floor(at / 4 / side)];
      const cell = Math.floor(y * cells / side) * cells + Math.floor(x * cells / side);
      for (let channel = 0; channel < 3; channel += 1) {
        sums[cell * 3 + channel] += pixels[at + channel];
      }
    }
    return sums.map((sum) => sum / (side / cells) ** 2);
  });
  return means[0].reduce((sum, value, at) => sum + Math.abs(value - means[1][at]), 0)
    / means[0].length;
}, base64);

/** The picture is shown, each code is outlined where it is, and a phone's photo is upright. */
export async function pictureChecks(page, pictures) {
  const seen = await scanFile(page, pictures.mixed.path);
  const report = JSON.parse(seen.json);
  const drawn = await outlines(page);
  check(drawn.onPicture && drawn.viewBox === `0 0 ${drawn.size.join(' ')}`,
    'the picture that was read is shown, with the outlines laid exactly on it', drawn);
  const places = report.detections.map((row) => row.occurrences.map((one) => box(
    one.geometry.points.map(({ x, y }) => [x, y]))));
  check(drawn.shapes.length === places.flat().length && drawn.shapes.every(({ index, points }) => {
    const [left, top, right, bottom] = box(points);
    return places[index].some((place) => left <= place[0] + 1 && top <= place[1] + 1
      && right >= place[2] - 1 && bottom >= place[3] - 1
      && right - left < (place[2] - place[0]) * 1.1 + 2);
  }), 'each code is outlined once, around the place the report gives', drawn.shapes);

  const fixture = readFileSync(pictures.mixed.path).toString('base64');
  const code = (shapes, wanted) => box(shapes.find(({ index }) => report.detections[index]
    .symbology === wanted).points);
  const upright = code(drawn.shapes, 'qr_code');
  const reach = drawn.size[0] * 0.01;
  for (const [index, jpeg] of (await turned(page, fixture)).entries()) {
    const again = await scanFile(page, { name: `photo-${index + 1}.jpg`, mimeType: 'image/jpeg',
      buffer: Buffer.from(jpeg, 'base64') });
    const now = await outlines(page);
    const row = JSON.parse(again.json).detections.findIndex((one) => one.symbology === 'qr_code');
    const placed = box(now.shapes.find((shape) => shape.index === row).points);
    const shown = await difference(page, fixture);
    check(shown < 12 && same(now.size, drawn.size)
      && placed.every((value, at) => Math.abs(value - upright[at]) < reach),
    `EXIF orientation ${index + 1}: upright, and the outline is on the QR code`,
    { shown, placed, upright, size: now.size });
  }
}

/**
 * What the page makes of an address written to mislead. `page` is a new one, `address` that of the
 * scanner page. The scan is a real one; only the text of its QR code is replaced in the report.
 */
export async function linkChecks(page, address, pictures) {
  await page.addInitScript(() => {
    window.Worker = class extends window.Worker {
      set onmessage(handler) {
        super.onmessage = (event) => {
          const row = event.data.report?.detections[0];
          if (row && window.written) {
            row.content.text = window.written;
            row.payload = { kind: 'url', url: window.written };
          }
          handler({ data: event.data });
        };
      }
    };
  });
  await page.goto(address);
  await ready(page);
  const show = async (text) => {
    await page.evaluate((value) => { window.written = value; }, text);
    await scanFile(page, pictures.qr.path);
    return page.evaluate(() => {
      const card = document.querySelector('.detection');
      const line = (query) => card.querySelector(query)?.textContent ?? null;
      return { text: line('.text'), bold: line('.text b'), site: line('.site bdi'),
        open: card.querySelector('.open')?.href ?? null, hint: line('.hint') !== null,
        note: line('.note') !== null };
    });
  };
  const honest = 'https://bank.example/pay';
  check(same(await show(honest), { text: honest, bold: 'bank.example', site: null, open: honest,
    hint: true, note: false }), 'a link shows the site it opens in bold, once');
  const alike = 'https://\u0440\u0430ypal.example/';
  const named = await show(alike);
  check(same(named, { text: alike, bold: null, site: 'xn--ypal-43d9g.example',
    open: 'https://xn--ypal-43d9g.example/', hint: true, note: false }),
  'a site in look-alike letters is not in bold, and the one that opens is named beside it', named);
  for (const [text, shown, what] of [
    ['https://bank.example@other.example/', 'https://bank.example@other.example/', 'a user name'],
    ['https://bank\u2800.example/', 'https://bank\u27E8U+2800\u27E9.example/', 'a blank pattern'],
    ['https://bank\u00AD.example/', 'https://bank\u27E8U+00AD\u27E9.example/', 'a soft hyphen'],
  ]) {
    const seen = await show(text);
    check(same(seen, { text: shown, bold: null, site: null, open: null, hint: false,
      note: shown !== text }), `an address with ${what} is shown whole and cannot be opened`, seen);
  }
  await page.close();
}

/** The rest of the page: `texts` is the catalog the browser reads, `codes` those of the package. */
export async function panelChecks(page, { texts, pictures, codes }) {
  await page.setViewportSize({ width: 400, height: 600 });
  let seen = await scanFile(page, pictures.mixed.path);
  const facts = await page.evaluate(() => ({
    drop: document.getElementById('drop').hidden,
    another: document.getElementById('another').textContent,
    count: document.querySelector('#summary .count').textContent,
    name: document.getElementById('image-name').textContent,
    bold: [...document.querySelectorAll('.text b')].map((site) => site.textContent),
    facts: document.getElementById('report-facts').textContent,
    json: document.getElementById('report').open,
    openTab: document.getElementById('open-tab').getAttribute('aria-label'),
    title: document.querySelector('h1').getClientRects().length,
    lines: document.querySelector('h1').offsetHeight,
    wraps: document.querySelector('h1').classList.contains('wraps'),
    over: document.documentElement.scrollWidth - innerWidth,
  }));
  check(facts.drop && facts.another === texts.another && facts.count === '2'
    && facts.name === 'mixed-code128-qr.png' && seen.summary.startsWith(texts.found),
  'a result folds the drop zone into one row: the count, the file and "Read another image"', facts);
  check(facts.over <= 0, 'a long file name does not widen the popup', facts.over);
  check(same(facts.bold, ['qrc-ai.com']), 'the site of the link is in bold', facts.bold);
  check(/ \u00B7 \d+ ms$/.test(facts.facts) && !facts.json && !/\d ms/.test(seen.summary),
    'the time of the scan is in the full report only', facts.facts);
  // Where the fonts of the computer are wide, the page gives a long name a second line on purpose.
  check(facts.openTab === texts.openTab && (facts.wraps ? facts.lines < 45 : facts.lines < 30),
    'the name holds on one line, or on two where it must, and the icon button has a name', facts);

  // The keyboard alone: the arrows change the mode, and the same image is read again.
  await page.locator('#profile input:checked').focus();
  const modes = [];
  for (let turn = 0; turn < 3; turn += 1) {
    const before = (await readState(page)).scan;
    await page.keyboard.press('ArrowRight');
    modes.push((await finished(page, before)).profile);
  }
  check(same([...modes].sort(), ['fast', 'frame', 'full']) && await page.evaluate(
    () => localStorage.getItem('qrscan.profile')) === modes[2],
  'the arrow keys choose each of the three modes, and the choice is kept', modes);

  const cards = page.locator('.detection');
  const emphasised = async () => (await page.$$eval('#outlines g', (all) => all
    .filter((shape) => shape.classList.contains('on')).map((shape) => shape.dataset.index)))
    .join(' ');
  await cards.nth(0).locator('.copy').focus();
  await cards.nth(1).hover();
  const both = await emphasised();
  await page.mouse.move(0, 0);
  const focused = await emphasised();
  await page.locator('#profile input:checked').focus();
  check(both.split(' ').sort().join(' ') === '0 1' && focused === '0' && await emphasised() === '',
    'the codes under the pointer and in focus are emphasised on the picture, and no other',
    { both, focused });

  // An image dropped anywhere on the page, here on a card of the result.
  const dropped = readFileSync(pictures.qr.path).toString('base64');
  const before = (await readState(page)).scan;
  await page.evaluate((data) => {
    const transfer = new DataTransfer();
    transfer.items.add(new File([Uint8Array.from(atob(data), (character) => character
      .charCodeAt(0))], 'dropped.png', { type: 'image/png' }));
    document.querySelector('.detection').dispatchEvent(new DragEvent('drop',
      { bubbles: true, cancelable: true, dataTransfer: transfer }));
  }, dropped);
  seen = await finished(page, before);
  check(same(seen.shown, pictures.qr.codes)
    && await page.textContent('#image-name') === 'dropped.png',
  'an image dropped on the result is read in its place', seen.shown);

  // One link in the popup: the promise that nothing is uploaded needs no scroll, in any language.
  const layout = await page.evaluate(async (locales) => {
    const rows = [];
    for (const locale of locales) {
      const catalog = await (await fetch(`_locales/${locale}/messages.json`)).json();
      document.documentElement.dir = ['ar', 'fa', 'he'].includes(locale) ? 'rtl' : 'ltr';
      for (const element of document.querySelectorAll('[data-msg]')) {
        element.textContent = catalog[element.dataset.msg].message;
      }
      const set = (query, key) => {
        document.querySelector(query).textContent = catalog[key].message;
      };
      set('#summary', 'found');
      set('.detection .copy', 'copy');
      set('.detection .open', 'openLink');
      set('.detection .hint', 'checkLink');
      dispatchEvent(new Event('resize'));
      rows.push({ locale, privacy: Math.round(document.getElementById('privacy')
        .getBoundingClientRect().bottom), over: document.documentElement.scrollWidth
        - innerWidth, title: document.querySelector('h1').offsetHeight });
    }
    return rows;
  }, codes);
  check(layout.length === codes.length && layout.every((row) => row.privacy <= 600
    && row.over <= 0), `the popup shows "Nothing is uploaded" without scrolling in ${codes.length} `
    + 'languages', layout.filter((row) => row.privacy > 600 || row.over > 0));
  const wrapped = layout.filter((row) => row.title > 30).map((row) => row.locale);
  console.log(`     the name takes two lines in: ${wrapped.join(' ') || 'no language'}`);

  await page.reload();
  await page.waitForFunction(() => document.getElementById('result').dataset.state === 'ready');
  check(await page.evaluate(() => !document.getElementById('about').open
    && document.getElementById('drop').hidden === false), 'the popup opens on the drop zone');
  await page.click('#about summary');
  check(await page.locator('#resources a').first().isVisible(),
    'one click shows the links to qrcode-ai.com');
}

/** Narrow, enlarged, in the user's own colours, or without motion. */
export async function comfortChecks(page, pictures) {
  await scanFile(page, pictures.mixed.path);
  for (const [width, what] of [[320, '320 px wide'], [640, '1280 px wide at 200 %']]) {
    await page.setViewportSize({ width, height: 640 });
    const over = await page.evaluate(() => [...document.querySelectorAll('main *')]
      .filter((element) => element.getClientRects().length && !element.closest('pre, .sr-only')
        && (element.getBoundingClientRect().right > innerWidth + 1
          || element.getBoundingClientRect().left < -1)).map((element) => element.id
        || element.className || element.tagName));
    check(over.length === 0, `${what}: nothing is cut and nothing scrolls sideways`, over);
  }
  await page.setViewportSize({ width: 1280, height: 800 });
  const wide = await page.evaluate(() => ({
    side: document.getElementById('detections').getBoundingClientRect().left
      >= document.getElementById('read').getBoundingClientRect().right,
    about: document.getElementById('about').open }));
  check(wide.side && wide.about, 'a wide tab sets the codes beside the picture, links shown', wide);
  await page.emulateMedia({ forcedColors: 'active' });
  const colours = await page.evaluate(() => [':checked', ':not(:checked)'].map((state) =>
    getComputedStyle(document.querySelector(`#profile input${state} + span`)).backgroundColor));
  check(colours[0] !== colours[1], 'forced colours: the chosen mode still stands out', colours);
  await page.emulateMedia({ forcedColors: 'none', reducedMotion: 'reduce' });
  check(await page.evaluate(() => {
    const style = getComputedStyle(document.querySelector('.detection'));
    return style.animationName === 'none' && getComputedStyle(document.getElementById('another'))
      .transitionDuration === '0s';
  }), 'reduced motion: nothing moves');
  await page.emulateMedia({ reducedMotion: 'no-preference' });
}
