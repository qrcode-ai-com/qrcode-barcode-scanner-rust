// The screenshots of the plugin's directory page, taken on the small sites of three invented brands.
//
//   node scripts/screenshots.mjs [--zip build/qr-code-ai-qr-barcode-scanner-0.1.4.zip]
//       [--scenes ../../docs/assets/scenes] [--out build/screenshots] [--wp latest] [--php 8.3]
//       [--only desktop|editor|phone] [--port 9410]
//
// Run `npm run build` first. The script starts WordPress Playground, installs the plugin zip, and
// builds each site as its owner would: a title, a theme that WordPress brings with colours of its
// own, a picture in the media library and one page with the scanner block. Then it takes, under OUT:
//   screenshot-1.png  2048 x 1280  a citrus shop: the page after a visitor chose a parcel's label
//   screenshot-2.png  2048 x 1440  an airline: its page in the editor, with the block's settings
//   screenshot-3.png  780 x 1600   a cafe: the code of its menu card, read on a phone
// Everything on them is WordPress and the plugin. The codes read are held to scenes.json. The
// buttons of the scanner take the colours each site gives to its own buttons.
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
const only = option('--only', '');
const port = Number(option('--port', '9410'));

// The sites: the scene of each, its colours by the slugs of the theme's palette, its buttons (their
// background and their text) and its words.
const SITES = [{
  scene: 'parcel',
  shot: 'desktop',
  title: 'Agrumo',
  tagline: 'Citrus from our orchard',
  page: 'Check a parcel',
  colours: { base: '#ffd21a', contrast: '#0a1a5c', 'accent-1': '#ffffff', 'accent-2': '#ffe680',
    'accent-3': '#0b2fd6', 'accent-4': '#0a1a5c', 'accent-5': '#ffffff' },
  button: ['accent-3', 'accent-1'],
  heading: 'Check your parcel',
  lead: 'Choose a photo of the label. This page reads its codes for you.',
  hint: 'The QR code opens the page of your order. The barcode is our stock number.',
}, {
  scene: 'boarding',
  shot: 'editor',
  title: 'Demo Air',
  tagline: 'From Sun to Sea',
  page: 'Check in',
  colours: { base: '#1238d6', contrast: '#ffffff', 'accent-1': '#ff7a33', 'accent-2': '#ffd27a',
    'accent-3': '#ff7a33', 'accent-4': '#0b1d6b', 'accent-5': '#ffffff' },
  button: ['accent-1', 'accent-4'],
  heading: 'Is your pass ready?',
  lead: 'Choose a photo of your boarding pass and see what its code says.',
  hint: 'The code holds your flight and your seat. Nothing leaves your phone.',
}, {
  scene: 'cafe',
  shot: 'phone',
  title: 'The corner cafe',
  tagline: 'Good coffee, good mornings',
  page: 'Menu',
  colours: { base: '#ffc56e', contrast: '#3a1708', 'accent-1': '#fff8ee', 'accent-2': '#ffdca6',
    'accent-3': '#b23c0c', 'accent-4': '#3a1708', 'accent-5': '#fff8ee' },
  button: ['accent-3', 'accent-1'],
  heading: 'See our menu',
  lead: 'Take a photo of the card on your table.',
}];
const THEME = 'twentytwentyfive';
const { scenes: known } = JSON.parse(readFileSync(join(scenes, 'scenes.json'), 'utf8'));
for (const own of SITES) {
  const scene = known.find(({ name }) => name === own.scene);
  if (!scene) throw new Error(`${scenes} has no scene ${own.scene}`);
  own.file = scene.image.file;
  own.picture = join(scenes, scene.image.file);
  own.expected = scene.codes.map(({ symbology, text }) => [symbology, text]).sort();
}

const heading = (own, size) => `<!-- wp:heading {"level":1,"style":{"typography":{"fontSize":"${size}","fontWeight":"800","letterSpacing":"-0.035em","lineHeight":"1"}}} -->
<h1 class="wp-block-heading" style="font-size:${size};font-weight:800;letter-spacing:-0.035em;line-height:1">${own.heading}</h1>
<!-- /wp:heading -->
<!-- wp:paragraph -->
<p>${own.lead}</p>
<!-- /wp:paragraph -->`;
const scanner = `<!-- wp:group {"style":{"border":{"radius":"16px"},"spacing":{"padding":{"top":"20px","right":"20px","bottom":"20px","left":"20px"}},"typography":{"fontSize":"15px"}},"backgroundColor":"accent-5","textColor":"accent-4","layout":{"type":"default"}} -->
<div class="wp-block-group has-accent-4-color has-accent-5-background-color has-text-color has-background" style="border-radius:16px;padding-top:20px;padding-right:20px;padding-bottom:20px;padding-left:20px;font-size:15px"><!-- wp:qrcode-barcode-scanner/scanner /--></div>
<!-- /wp:group -->`;
const content = (own, image) => (own.shot === 'phone' ? `${heading(own, '40px')}
${scanner}` : `<!-- wp:group {"align":"wide","style":{"spacing":{"padding":{"bottom":"180px"}}},"layout":{"type":"default"}} -->
<div class="wp-block-group alignwide" style="padding-bottom:180px"><!-- wp:columns {"style":{"spacing":{"blockGap":{"left":"36px"}}}} -->
<div class="wp-block-columns"><!-- wp:column {"width":"40%"} -->
<div class="wp-block-column" style="flex-basis:40%">${heading(own, '50px')}
<!-- wp:image {"id":${image.id},"sizeSlug":"full","style":{"border":{"radius":"18px"}}} -->
<figure class="wp-block-image size-full has-custom-border"><img src="${image.url}" alt="" class="wp-image-${image.id}" style="border-radius:18px"/></figure>
<!-- /wp:image -->
<!-- wp:paragraph {"fontSize":"small"} -->
<p class="has-small-font-size">${own.hint}</p>
<!-- /wp:paragraph --></div>
<!-- /wp:column -->
<!-- wp:column {"width":"60%"} -->
<div class="wp-block-column" style="flex-basis:60%">${scanner}</div>
<!-- /wp:column --></div>
<!-- /wp:columns --></div>
<!-- /wp:group -->`);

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
// A small window, so that its text stays readable at the width of the directory page, in enough
// pixels for a scanner to read each code from the picture itself.
const DESKTOP = { viewport: { width: 1024, height: 640 }, deviceScaleFactor: 2 };
// The editor needs a little more: its canvas puts the two columns side by side from 782 px.
const EDITOR = { viewport: { width: 1088, height: 765 }, deviceScaleFactor: 2048 / 1088 };
const PHONE = { viewport: { width: 390, height: 800 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true };
mkdirSync(out, { recursive: true });

/** Chooses the scene's picture as a visitor does, and holds the codes shown to scenes.json. */
async function read(page, { picture, expected }) {
  await page.locator('[data-qrbs="file"]').first().setInputFiles(picture);
  await page.waitForFunction(() => ['result', 'empty', 'inconclusive', 'error']
    .includes(document.querySelector('[data-qrbs="result"]').dataset.state));
  const shown = await page.$$eval('.qrbs__detection', (rows) => rows.map((row) =>
    [row.dataset.symbology, row.querySelector('.qrbs__text').textContent]));
  if (JSON.stringify(shown.sort()) !== JSON.stringify(expected)) {
    throw new Error(`the page shows ${JSON.stringify(shown)}, not ${JSON.stringify(expected)}`);
  }
  // The picture with its marks, and no button in its pressed or pointed state.
  await page.waitForFunction((count) => document.querySelectorAll('.qrbs__mark').length === count, expected.length);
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

  for (const own of SITES.filter(({ shot }) => !only || shot === only)) {
    // The site, through WordPress's own REST API.
    await open('/wp-admin/post-new.php?post_type=page');
    await page.waitForFunction(() => window.wp?.apiFetch && wp.data?.select('core')
      && wp.data.select('core').getCurrentTheme());
    const made = await page.evaluate(async ({ own: { title, tagline, colours, button, file: name }, photo }) => {
      const { apiFetch } = wp;
      const bytes = Uint8Array.from(atob(photo), (character) => character.charCodeAt(0));
      const form = new FormData();
      form.append('file', new File([bytes], name, { type: 'image/jpeg' }));
      const image = await apiFetch({ path: '/wp/v2/media', method: 'POST', body: form });
      for (const { id } of await apiFetch({ path: '/wp/v2/pages?per_page=50' })) {
        await apiFetch({ path: `/wp/v2/pages/${id}?force=true`, method: 'DELETE' });
      }
      await apiFetch({ path: '/wp/v2/settings', method: 'POST', data: { title, description: tagline } });
      await apiFetch({ path: '/wp/v2/users/me', method: 'POST', data: { name: title } });
      const styles = wp.data.select('core').__experimentalGetCurrentGlobalStylesId();
      const [background, text] = button.map((slug) => `var:preset|color|${slug}`);
      await apiFetch({ path: `/wp/v2/global-styles/${styles}`, method: 'POST', data: {
        settings: { color: { palette: { theme: Object.entries(colours)
          .map(([slug, color]) => ({ slug, color, name: slug })) } } },
        styles: { elements: { link: { color: { text: 'var:preset|color|contrast' } },
          button: { color: { background, text } } } },
      } });
      return { id: image.id, url: image.source_url };
    }, { own, photo: readFileSync(own.picture).toString('base64') });
    const post = await page.evaluate(({ title, body }) => wp.apiFetch({ path: '/wp/v2/pages',
      method: 'POST', data: { title, content: body, status: 'publish', template: 'page-no-title' } })
      .then(({ id, link: address }) => ({ id, address })), { title: own.page, body: content(own, made) });

    if (own.shot === 'editor') {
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
      await canvas.locator('.wp-block-navigation').getByText(own.page).first().waitFor();
      await canvas.locator('.components-spinner').first().waitFor({ state: 'detached' });
      await canvas.locator('.qrbs[data-qrbs-colours]').waitFor();
      await canvas.locator('body').evaluate(() => window.scrollTo(0, 0));
      await page.waitForTimeout(1500);
      await shoot(page, 'screenshot-2.png');
      continue;
    }
    // A visitor, without a session.
    const visitor = await newContext(own.shot === 'phone' ? PHONE : DESKTOP);
    const visit = await visitor.newPage();
    // Twice: a font that comes late the first time is there from the start the second time.
    await visit.goto(post.address);
    await visit.evaluate(() => document.fonts.ready);
    await visit.goto(post.address);
    await read(visit, own);
    await shoot(visit, own.shot === 'phone' ? 'screenshot-3.png' : 'screenshot-1.png');
    await visitor.close();
  }
  await context.close();
} finally {
  await browser.close();
  await site[Symbol.asyncDispose]?.();
  await site.server?.close?.();
}
process.exit(0);
