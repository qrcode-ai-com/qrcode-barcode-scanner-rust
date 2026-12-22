// The screenshots of the plugin's directory page, taken on a small site of an invented brand.
//
//   node scripts/screenshots.mjs [--zip build/qr-code-ai-qr-barcode-scanner-0.1.4.zip]
//       [--scenes ../../docs/assets/scenes] [--out build/screenshots] [--wp latest] [--php 8.3]
//       [--port 9410]
//
// Run `npm run build` first. The script starts WordPress Playground, installs the plugin zip, and
// builds the site as its owner would: a title, a theme that WordPress brings with colours of its
// own, a picture in the media library and one page with the scanner block. Then it takes, under OUT:
//   screenshot-1.png  1280 x 800   the page after a visitor chose the picture
//   screenshot-2.png  1280 x 900   the same page in the editor, with the block's settings
//   screenshot-3.png  780 x 1688   the same scan on a phone
// Everything on them is WordPress and the plugin. The codes read are held to scenes.json.
// `npm run assets -- --screenshots OUT` checks the pictures and copies them to directory-assets/.
import { mkdirSync, readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { runCLI } from '@wp-playground/cli';
import { chromium } from 'playwright';

const HERE = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const ROOT = resolve(HERE, '..', '..');
const SLUG = 'qr-code-ai-qr-barcode-scanner';
const { version } = JSON.parse(readFileSync(join(HERE, 'package.json'), 'utf8'));
const option = (name, fallback) => {
  const index = process.argv.indexOf(name);
  return index >= 0 && process.argv[index + 1] ? process.argv[index + 1] : fallback;
};
const zip = resolve(option('--zip', join(HERE, 'build', `${SLUG}-${version}.zip`)));
const scenes = resolve(option('--scenes', join(ROOT, 'docs', 'assets', 'scenes')));
const out = resolve(option('--out', join(HERE, 'build', 'screenshots')));
const port = Number(option('--port', '9410'));

// The site: its scene, its colours by the slugs of the theme's palette, and its words.
const SITE = {
  scene: 'parcel',
  title: 'Agrumo',
  tagline: 'Citrus from our orchard',
  page: 'Check a parcel',
  colours: { base: '#ffd21a', contrast: '#0a1a5c', 'accent-1': '#ffffff', 'accent-2': '#ffe680',
    'accent-3': '#0b2fd6', 'accent-4': '#33407a', 'accent-5': '#ffffff' },
  heading: 'Check your parcel',
  lead: 'Choose a photo of the label. This page reads its codes for you.',
  hint: 'The QR code opens the page of your order. The barcode is our stock number.',
};
const THEME = 'twentytwentyfive';
const scene = JSON.parse(readFileSync(join(scenes, 'scenes.json'), 'utf8')).scenes
  .find(({ name }) => name === SITE.scene);
if (!scene) throw new Error(`${scenes} has no scene ${SITE.scene}`);
const picture = join(scenes, scene.image.file);
const expected = scene.codes.map(({ symbology, text }) => [symbology, text]).sort();

const content = (image) => `<!-- wp:group {"align":"wide","style":{"spacing":{"padding":{"bottom":"180px"}}},"layout":{"type":"default"}} -->
<div class="wp-block-group alignwide" style="padding-bottom:180px"><!-- wp:columns {"style":{"spacing":{"blockGap":{"left":"36px"}}}} -->
<div class="wp-block-columns"><!-- wp:column {"width":"40%"} -->
<div class="wp-block-column" style="flex-basis:40%"><!-- wp:heading {"level":1,"style":{"typography":{"fontSize":"50px","fontWeight":"800","letterSpacing":"-0.035em","lineHeight":"1"}}} -->
<h1 class="wp-block-heading" style="font-size:50px;font-weight:800;letter-spacing:-0.035em;line-height:1">${SITE.heading}</h1>
<!-- /wp:heading -->
<!-- wp:paragraph -->
<p>${SITE.lead}</p>
<!-- /wp:paragraph -->
<!-- wp:image {"id":${image.id},"sizeSlug":"full","style":{"border":{"radius":"18px"}}} -->
<figure class="wp-block-image size-full has-custom-border"><img src="${image.url}" alt="" class="wp-image-${image.id}" style="border-radius:18px"/></figure>
<!-- /wp:image -->
<!-- wp:paragraph {"fontSize":"small"} -->
<p class="has-small-font-size">${SITE.hint}</p>
<!-- /wp:paragraph --></div>
<!-- /wp:column -->
<!-- wp:column {"width":"60%"} -->
<div class="wp-block-column" style="flex-basis:60%"><!-- wp:group {"style":{"border":{"radius":"11px"},"typography":{"fontSize":"15px"}},"backgroundColor":"accent-5","layout":{"type":"default"}} -->
<div class="wp-block-group has-accent-5-background-color has-background" style="border-radius:11px;font-size:15px"><!-- wp:qrcode-barcode-scanner/scanner /--></div>
<!-- /wp:group --></div>
<!-- /wp:column --></div>
<!-- /wp:columns --></div>
<!-- /wp:group -->`;

const site = await runCLI({ command: 'server', php: option('--php', '8.3'),
  wp: option('--wp', 'latest'), port, quiet: true, workers: 1,
  'define-bool': { WP_HTTP_BLOCK_EXTERNAL: true } });
const base = String(site.serverUrl).replace(/\/$/, '');
const browser = await chromium.launch({ channel: 'chromium',
  args: ['--disable-features=PaintHolding'] });
const newContext = async (options) => {
  const context = await browser.newContext({ locale: 'en-US', ...options });
  context.setDefaultTimeout(180000);
  return context;
};
// A picture of 1280 x 900 that shows a window of 1024 x 720, so that its text stays readable at
// the width of the directory page.
const DESKTOP = { viewport: { width: 1024, height: 640 }, deviceScaleFactor: 1.25 };
// The editor needs a little more: its canvas puts the two columns side by side from 782 px.
const EDITOR = { viewport: { width: 1088, height: 765 }, deviceScaleFactor: 1280 / 1088 };
mkdirSync(out, { recursive: true });

/** Chooses the scene's picture as a visitor does, and holds the codes shown to scenes.json. */
async function read(page) {
  await page.locator('[data-qrbs="file"]').first().setInputFiles(picture);
  await page.waitForFunction(() => ['result', 'empty', 'inconclusive', 'error']
    .includes(document.querySelector('[data-qrbs="result"]').dataset.state));
  const shown = await page.$$eval('.qrbs__detection', (rows) => rows.map((row) =>
    [row.dataset.symbology, row.querySelector('.qrbs__text').textContent]));
  if (JSON.stringify(shown.sort()) !== JSON.stringify(expected)) {
    throw new Error(`the page shows ${JSON.stringify(shown)}, not ${JSON.stringify(expected)}`);
  }
  console.log(`read ${expected.map(([, text]) => text).join(' and ')}`);
}
async function shoot(page, name) {
  await page.evaluate(() => document.fonts.ready);
  await page.screenshot({ path: join(out, name), animations: 'disabled', caret: 'hide' });
  console.log(`wrote ${join(out, name)}`);
}

try {
  const context = await newContext(EDITOR);
  let page = await context.newPage();
  const open = async (path) => {
    await page.close();
    page = await context.newPage();
    page.on('dialog', (dialog) => { void dialog.accept(); });
    await page.goto(`${base}${path}`);
  };

  // The plugin, installed from its zip.
  await page.goto(`${base}/wp-login.php`);
  await page.locator('#user_login').fill('admin');
  await page.locator('#user_pass').fill('password');
  await page.locator('#wp-submit').click();
  // The dashboard is enough once it is there: its news boxes can wait on a site without network.
  await page.locator('#wpadminbar').waitFor({ state: 'attached' });
  await open('/wp-admin/plugin-install.php?tab=upload');
  await page.locator('#pluginzip').setInputFiles(zip);
  await page.locator('#install-plugin-submit').click();
  const activate = page.locator('a[href*="action=activate"]').first();
  const link = new URL(await activate.getAttribute('href'), page.url());
  await open(link.href.slice(base.length));

  await open('/wp-admin/themes.php');
  const theme = page.locator(`a[href*="action=activate"][href*="stylesheet=${THEME}"]`).first();
  if (await theme.count()) {
    await open(new URL(await theme.getAttribute('href'), page.url()).href.slice(base.length));
  }

  // The site, through WordPress's own REST API.
  await open('/wp-admin/post-new.php?post_type=page');
  await page.waitForFunction(() => window.wp?.apiFetch && wp.data?.select('core')
    && wp.data.select('core').getCurrentTheme());
  const made = await page.evaluate(async ({ SITE: own, photo, name }) => {
    const { apiFetch } = wp;
    const bytes = Uint8Array.from(atob(photo), (character) => character.charCodeAt(0));
    const form = new FormData();
    form.append('file', new File([bytes], name, { type: 'image/jpeg' }));
    const image = await apiFetch({ path: '/wp/v2/media', method: 'POST', body: form });
    for (const { id } of await apiFetch({ path: '/wp/v2/pages?per_page=50' })) {
      await apiFetch({ path: `/wp/v2/pages/${id}?force=true`, method: 'DELETE' });
    }
    await apiFetch({ path: '/wp/v2/settings', method: 'POST',
      data: { title: own.title, description: own.tagline } });
    await apiFetch({ path: '/wp/v2/users/me', method: 'POST', data: { name: own.title } });
    const styles = wp.data.select('core').__experimentalGetCurrentGlobalStylesId();
    await apiFetch({ path: `/wp/v2/global-styles/${styles}`, method: 'POST', data: {
      settings: { color: { palette: { theme: Object.entries(own.colours)
        .map(([slug, color]) => ({ slug, color, name: slug })) } } },
      styles: { elements: { link: { color: { text: 'var:preset|color|contrast' } } } },
    } });
    return { id: image.id, url: image.source_url };
  }, { SITE, photo: readFileSync(picture).toString('base64'), name: scene.image.file });
  const post = await page.evaluate(({ title, body }) => wp.apiFetch({ path: '/wp/v2/pages',
    method: 'POST', data: { title, content: body, status: 'publish', template: 'page-no-title' } })
    .then(({ id, link: address }) => ({ id, address })), { title: SITE.page, body: content(made) });

  // 2 · the editor.
  await open(`/wp-admin/post.php?post=${post.id}&action=edit`);
  await page.waitForFunction(() => window.wp?.data?.select('core/block-editor')?.getBlockCount() > 0);
  await page.evaluate(() => {
    wp.data.dispatch('core/preferences')?.set('core/edit-post', 'welcomeGuide', false);
    // View > Show template: the page with the site's header, as visitors have it.
    wp.data.dispatch('core/editor').setRenderingMode('template-locked');
    const [clientId] = wp.data.select('core/block-editor')
      .getBlocksByName('qrcode-barcode-scanner/scanner');
    wp.data.dispatch('core/block-editor').selectBlock(clientId);
    wp.data.dispatch('core/edit-post')?.openGeneralSidebar?.('edit-post/block');
  });
  await page.getByText('Show a credit line').first().waitFor();
  await page.waitForTimeout(3000);
  await page.evaluate(() => {
    const [clientId] = wp.data.select('core/block-editor')
      .getBlocksByName('qrcode-barcode-scanner/scanner');
    wp.data.dispatch('core/block-editor').selectBlock(clientId);
  });
  const canvas = page.frameLocator('iframe[name="editor-canvas"]');
  await canvas.locator('.wp-block-image img').first().evaluate((image) => image.decode());
  // The header of the template comes later than the content, and its menu last.
  await canvas.locator('.wp-block-site-title').first().waitFor();
  await canvas.locator('.wp-block-navigation').getByText(SITE.page).first().waitFor();
  await canvas.locator('.components-spinner').first().waitFor({ state: 'detached' });
  await canvas.locator('body').evaluate(() => window.scrollTo(0, 0));
  await page.waitForTimeout(1500);
  await shoot(page, 'screenshot-2.png');
  await context.close();

  // 1 and 3 · visitors, without a session.
  for (const [name, options] of [['screenshot-1.png', DESKTOP], ['screenshot-3.png',
    { viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true }]]) {
    const visitor = await newContext(options);
    const visit = await visitor.newPage();
    await visit.goto(post.address);
    await read(visit);
    if (options.isMobile) {
      await visit.evaluate(() => {
        const box = document.querySelector('[data-qrbs-root]').getBoundingClientRect();
        window.scrollTo(0, box.bottom + window.scrollY - window.innerHeight + 24);
      });
    }
    await shoot(visit, name);
    await visitor.close();
  }
} finally {
  await browser.close();
  await site[Symbol.asyncDispose]?.();
  await site.server?.close?.();
}
process.exit(0);
