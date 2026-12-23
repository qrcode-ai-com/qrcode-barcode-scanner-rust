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
// It writes preview.png, preview-dark.png and social-card.jpg to OUT_DIR: the pictures of the README and
// the one a shared link shows. Run it from a project that installed Playwright.
import { mkdir, readFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { lastScan, sharedChecks } from '../../test/page-checks.mjs';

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
// The page as a shared link shows it, 1200 x 630: its name, its title, a picture and what was read in
// it, large enough for a small preview. The menu, the gallery and the settings are left out.
const SOCIAL = `
  #menu, .menu-button, .choose, .gallery, .profile, .more-of-the-scan, .reading, footer, .quality, #summary { display: none !important; }
  :root { --stage: 24.75rem; }
  .lit-by-picture { min-height: 100vh; }
  .site, main { max-width: none; padding-inline: 3rem; }
  .site { padding-block: 1.75rem 0; }
  .brand { font-size: 1.25rem; } .brand span span { font-size: 1.0625rem; } .brand img { width: 3.25rem; height: 3.25rem; }
  .intro { padding-block: 0.75rem 1.125rem; } .intro p { display: none; }
  h1 { font-size: 3.375rem !important; }
  .scanner { grid-template: "stage result" auto / calc(var(--stage) * 1.5) minmax(0, 1fr); }
  .cards { margin-top: 0; gap: 1rem; } .card { padding: 1.25rem; } .card h3 { font-size: 1.375rem; } .symbology { font-size: 1.0625rem; }
  .value { font-size: 1.375rem; } .card .button { font-size: 1.125rem; }`;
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
    await context.close();
  }

  {
    const context = await browser.newContext({ viewport: { width: 1200, height: 630 }, colorScheme: 'light', reducedMotion: 'reduce' });
    const page = await context.newPage();
    await page.goto(url);
    await lastScan(page, 0);
    await page.addStyleTag({ content: SOCIAL });
    await page.waitForTimeout(300);
    await page.screenshot({ path: join(out, 'social-card.jpg'), type: 'jpeg', quality: 90 });
    await context.close();
  }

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
      await context.close();
    }
  }
} finally {
  await browser.close();
}
console.log(failures.length === 0 ? 'page: every check passed' : `page: ${failures.length} check(s) failed`);
process.exit(failures.length === 0 ? 0 : 1);
