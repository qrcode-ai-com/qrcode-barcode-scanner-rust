// Checks of the Vite example beyond the page contract, in a real browser:
//
//   node page.mjs URL FIXTURE NOT_AN_IMAGE OUT_DIR [--channel NAME] [--scenes DIR]
//
// First the checks this page shares with the CodePen demo, listed in examples/test/page-checks.mjs.
// Then what is particular to a page that search engines read:
//   1. The page asks nothing of another site.
//   2. The served HTML holds the text without any script: one h1, the title, the description, the
//      canonical address, the pictures that a shared link shows, and the ten qrcode-ai.com pages.
//   3. The structured data is what the page shows: the same questions with the same answers.
//   4. Each picture has its size and its alternative text; those under the scanner load late.
//   5. The formats section shows codes that the scanner reads in those pictures.
//   6. What is long is folded on a phone and whole in a wide window.
//   7. The keyboard reaches each part that scrolls sideways, and the chosen reading mode is readable
//      in both themes and marked in a high contrast theme.
//   8. The film is a picture of the page. The player of YouTube takes its place after a press only.
// This is the English page: languages.mjs opens the page in every language.
// It writes preview.png, preview-dark.png and social-card.jpg to OUT_DIR: the pictures of the README and
// the one a shared link shows. Run it from a project that installed Playwright.
import { mkdir, readFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { lastScan, sharedChecks } from '../../test/page-checks.mjs';
import { socialCard } from './social.mjs';

const args = process.argv.slice(2);
const option = (name) => {
  const at = args.indexOf(name);
  return at >= 0 ? args.splice(at, 2)[1] : undefined;
};
const channel = option('--channel');
const scenes = option('--scenes') ?? resolve(dirname(fileURLToPath(import.meta.url)), '../../../docs/assets/scenes');
const [url, fixture, notImage, out] = args;
if (!url || !fixture || !notImage || !out) {
  console.error('usage: node page.mjs URL FIXTURE NOT_AN_IMAGE OUT_DIR [--channel NAME] [--scenes DIR]');
  process.exit(2);
}
const { chromium } = createRequire(join(process.cwd(), 'package.json'))('playwright');
const PUBLIC = 'https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/';
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'}  ${what}`);
  if (!ok) failures.push(what);
};
const browser = await chromium.launch({ channel });
const squeeze = (value) => value.replace(/\s+/g, ' ').trim();

try {
  await mkdir(out, { recursive: true });
  await sharedChecks({ browser, url, fixture, notImage, scenes, check });

  // 1. The network, then the pictures of the README and of a shared link.
  for (const colorScheme of ['light', 'dark']) {
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, colorScheme, deviceScaleFactor: 2 });
    const requests = [];
    context.on('request', (request) => requests.push(request.url()));
    const page = await context.newPage();
    await page.goto(url);
    const read = await lastScan(page, 0);
    await page.waitForFunction(() => [...document.images].every((image) => image.complete || image.loading === 'lazy'));
    await page.waitForTimeout(1200);
    await page.screenshot({ path: join(out, colorScheme === 'light' ? 'preview.png' : 'preview-dark.png'), animations: 'disabled' });
    await page.evaluate(async () => {
      for (let y = 0; y < document.body.scrollHeight; y += 400) { window.scrollTo(0, y); await new Promise((next) => { setTimeout(next, 30); }); }
    });
    const outside = requests.filter((address) => !/^(blob|data):/.test(address) && !address.startsWith(new URL(url).origin));
    check(read.state === 'result' && outside.length === 0, `${colorScheme}: the whole page asks nothing of another site (${outside.join(' ') || 'nothing'})`);
    const contrast = await page.evaluate(() => {
      const small = document.querySelector('.segments input:checked + span small');
      const numbers = (colour) => colour.match(/[\d.]+/g).map(Number);
      const light = (colour) => colour.map((value) => value / 255).map((value) => (value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4))
        .reduce((sum, value, at) => sum + value * [0.2126, 0.7152, 0.0722][at], 0);
      const back = numbers(getComputedStyle(small.parentElement).backgroundColor);
      const { color, opacity } = getComputedStyle(small);
      const text = numbers(color).map((value, at) => value * opacity + back[at] * (1 - opacity));
      const [high, low] = [light(text), light(back)].sort((a, b) => b - a);
      return (high + 0.05) / (low + 0.05);
    });
    check(contrast >= 4.5, `${colorScheme}: the name of the chosen reading mode is readable, ${contrast.toFixed(2)} to 1`);
    await page.emulateMedia({ colorScheme, forcedColors: 'active' });
    const marked = await page.evaluate(() => {
      const text = (selector) => getComputedStyle(document.querySelector(selector)).color;
      const ring = (selector) => getComputedStyle(document.querySelector(selector)).outlineStyle;
      return [text('.segments input:checked + span') !== text('.segments input:not(:checked) + span'),
        ring('.picture[aria-pressed="true"] img') !== ring('.picture[aria-pressed="false"] img')];
    });
    check(marked.every(Boolean), `${colorScheme}: a high contrast theme shows the chosen reading mode and picture (${marked})`);
    await context.close();
  }

  await socialCard(browser, url, join(out, 'social-card.jpg'));

  // 2 to 4. The HTML as a crawler that runs no script gets it.
  {
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, javaScriptEnabled: false });
    const page = await context.newPage();
    await page.goto(url);
    const facts = await page.evaluate(() => ({
      title: document.title, h1: [...document.querySelectorAll('h1')].map((node) => node.textContent),
      meta: Object.fromEntries([...document.querySelectorAll('meta[name], meta[property]')].map((node) => [node.getAttribute('name') ?? node.getAttribute('property'), node.content])),
      canonical: [...document.querySelectorAll('link[rel="canonical"]')].map((node) => node.href),
      levels: [...document.querySelectorAll('h1, h2, h3')].map((node) => Number(node.tagName[1])),
      headings: [...document.querySelectorAll('.reading h2')].map((node) => node.textContent),
      data: [...document.querySelectorAll('script[type="application/ld+json"]')].map((node) => node.textContent),
      asked: [...document.querySelectorAll('.questions details')].map((node) => [node.querySelector('summary').textContent, node.querySelector('p').textContent]),
      open: document.querySelectorAll('.questions details[open]').length,
      links: [...document.querySelectorAll('a[href^="http"]')].map((node) => ({ href: node.href, text: node.textContent.trim() || node.querySelector('img')?.alt, blank: node.target === '_blank', rel: node.rel })),
      images: [...document.querySelectorAll('img')].map((node) => ({ src: node.getAttribute('src'), alt: node.getAttribute('alt'), sized: node.hasAttribute('width') && node.hasAttribute('height'),
        late: node.loading === 'lazy', below: node.closest('.reading') !== null })),
      words: document.querySelector('.reading').textContent.split(/\s+/).length,
    }));
    check(facts.h1.length === 1 && facts.h1[0] === 'Scan a QR code or barcode from an image' && facts.title === 'Scan a QR code or barcode from an image | QR Code AI', `one h1 and the title: ${facts.title}`);
    check(facts.levels.every((level, index) => index === 0 || level <= facts.levels[index - 1] + 1), 'no heading level is skipped');
    const { description } = facts.meta;
    check(description.length >= 110 && description.length <= 165 && facts.meta['og:title'] && facts.meta['og:description'] && facts.meta['twitter:card'] === 'summary_large_image', `the description has ${description.length} characters`);
    check(facts.canonical.length === 1 && facts.canonical[0] === PUBLIC && facts.meta['og:url'] === PUBLIC, `the canonical address: ${facts.canonical.join(' ')}`);
    const card = facts.meta['og:image'];
    const file = card.startsWith(PUBLIC) ? await context.request.get(new URL(card.slice(PUBLIC.length), url).href) : null;
    const size = file?.ok() ? await browser.newPage().then(async (one) => {
      const measured = await one.evaluate(async (data) => { const image = new Image(); image.src = `data:image/jpeg;base64,${data}`; await image.decode(); return [image.naturalWidth, image.naturalHeight]; }, (await file.body()).toString('base64'));
      await one.close();
      return measured;
    }) : [];
    check(size.join('x') === `${facts.meta['og:image:width']}x${facts.meta['og:image:height']}` && size.join('x') === '1200x630' && facts.meta['twitter:image'] === card && facts.meta['og:image:alt'],
      `the picture of a shared link: ${card} ${size.join('x')}`);
    check(facts.words > 350 && facts.headings.length >= 7, `the text is in the HTML: ${facts.words} words under ${facts.headings.join(' | ')}`);
    const graph = JSON.parse(facts.data[0])['@graph'];
    const app = graph.find((one) => one['@type'] === 'WebApplication');
    const pageOfQuestions = graph.find((one) => one['@type'] === 'FAQPage');
    check(facts.data.length === 1 && app.url === PUBLIC && app.offers.price === '0' && app.image === card, `the structured data names the application: ${app.name}`);
    check(JSON.stringify(pageOfQuestions.mainEntity.map((one) => [one.name, one.acceptedAnswer.text])) === JSON.stringify(facts.asked.map((pair) => pair.map(squeeze))) && facts.asked.length > 4 && facts.open === 1,
      `the structured questions are the ${facts.asked.length} of the page, word for word, and the first is open`);
    const vague = facts.links.filter(({ text: said }) => !said || /^(here|click here|read more|link|more)$/i.test(said));
    const ours = new Set(facts.links.filter(({ href }) => href.startsWith('https://qrcode-ai.com/en-US/')).map(({ href }) => href));
    check(vague.length === 0 && ours.size === 10, `every link says where it goes, and ${ours.size} pages of qrcode-ai.com are linked`);
    const unsafe = facts.links.filter(({ blank, rel }) => blank && !rel.includes('noopener'));
    check(unsafe.length === 0, `links to another tab keep it apart from this page (${unsafe.length} do not)`);
    const wrong = facts.images.filter(({ alt, sized, late, below }) => alt === null || !sized || late !== below);
    check(wrong.length === 0, `${facts.images.length} pictures have a size and an alternative text, and those under the scanner load late (${wrong.map(({ src }) => src).join(' ') || 'all do'})`);
    await context.close();
  }

  // 5 and 6. The formats section, and what is folded.
  {
    const { scenes: listed } = JSON.parse(await readFile(join(scenes, 'scenes.json'), 'utf8'));
    for (const [width, height] of [[1280, 800], [390, 844]]) {
      const context = await browser.newContext({ viewport: { width, height } });
      const page = await context.newPage();
      await page.goto(url);
      await lastScan(page, 0);
      if (width > 1000) {
        const [drawn, live] = await page.evaluate(() => {
          const points = (text) => text.match(/-?[\d.]+/g).map(Number);
          return [[...document.querySelectorAll('.scene.found .edge')].map((node) => points(node.getAttribute('d'))),
            [...document.querySelectorAll('#outlines .edge')].map((node) => points(node.getAttribute('points')))];
        });
        const far = Math.max(...live.flatMap((shape, index) => shape.map((value, at) => Math.abs(value - (drawn[index]?.[at] ?? 0)))));
        check(drawn.length === 2 && far < 6, `the outlines drawn under "How to scan" are the ones the scan draws, ${far.toFixed(1)} pixels off at most`);
      }
      const seen = await page.evaluate(() => ({
        shown: [...document.querySelectorAll('.families figure')].map((node) => [node.dataset.scene, node.dataset.symbology, node.querySelector('code').textContent]),
        folds: [...document.querySelectorAll('details.fold')].map((node) => [node.open, node.querySelector('summary').offsetHeight > 0]), height: document.documentElement.scrollHeight }));
      if (width > 1000) {
        check(seen.shown.length === 4 && seen.shown.every(([scene, symbology, held]) => listed.find(({ name }) => name === scene).codes.some((code) => code.symbology === symbology && code.text === held)),
          `the formats section shows codes of the gallery: ${seen.shown.map((one) => one.join(' ')).join(', ')}`);
      }
      check(seen.folds.length === 3 && seen.folds.every(([open, line]) => open === (width > 1000) && line === (width < 1000)), `${width} px wide: ${seen.folds.filter(([open]) => open).length} of ${seen.folds.length} long parts are open, the page is ${seen.height} px high`);
      if (width < 1000) {
        await page.click('details.fold > summary >> nth=0');
        check(await page.isVisible('#snippet'), 'a folded part opens');
      }
      const unreached = await page.evaluate(() => [...document.querySelectorAll('ol, pre')].filter((node) => node.clientWidth > 0
        && (node.scrollWidth > node.clientWidth + 1 || node.scrollHeight > node.clientHeight + 1) && ['auto', 'scroll'].includes(getComputedStyle(node).overflowX)
        && node.tabIndex < 0 && node.querySelector('a, button') === null).map((node) => `${node.localName}.${node.className || node.id}`));
      check(unreached.length === 0, `${width} px wide: the keyboard reaches each part that scrolls (${unreached.join(' ') || 'all'})`);
      await context.close();
    }
  }

  // 8. The film. This test answers for YouTube, so it needs no network.
  {
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 } });
    const asked = [];
    await context.route((address) => address.protocol.startsWith('http') && address.origin !== new URL(url).origin, (route) => {
      asked.push(route.request().url());
      return route.fulfill({ contentType: 'text/html', body: '<title>player</title>' });
    });
    const page = await context.newPage();
    await page.goto(url);
    await page.locator('.film button').scrollIntoViewIfNeeded();
    await page.waitForFunction(() => document.querySelector('.film img').naturalWidth > 0);
    const before = asked.length;
    const place = await page.locator('.film img').boundingBox();
    await page.click('.film button');
    await page.waitForFunction(() => document.activeElement?.localName === 'iframe');
    const player = await page.evaluate(() => { const { src, title, allowFullscreen, referrerPolicy } = document.querySelector('.film iframe'); return { src, title, allowFullscreen, referrerPolicy }; });
    const taken = await page.locator('.film iframe').boundingBox();
    check(before === 0 && asked.length === 1 && asked[0] === player.src && player.src === 'https://www.youtube-nocookie.com/embed/pNo1yQArn6o?hl=en&autoplay=1'
      && player.title !== '' && player.allowFullscreen && player.referrerPolicy === 'strict-origin-when-cross-origin',
    `the film asks YouTube after a press only: ${before} before, then ${asked.join(' ')}`);
    check(Math.abs(place.width - taken.width) < 1 && Math.abs(place.height - taken.height) < 1, `the player takes the place of the picture, ${Math.round(taken.width)}x${Math.round(taken.height)}`);
    await context.close();
  }
} finally {
  await browser.close();
}
console.log(failures.length === 0 ? 'page: every check passed' : `page: ${failures.length} check(s) failed`);
process.exit(failures.length === 0 ? 0 : 1);
