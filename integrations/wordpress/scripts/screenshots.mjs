// The screenshots of the plugin's directory page, taken on the small sites of three invented brands.
//
//   node scripts/screenshots.mjs [--locale en_US] [--scenes ../../docs/assets/scenes]
//       [--zip build/qr-code-ai-qr-barcode-scanner-0.1.6.zip] [--out build/screenshots/LOCALE]
//       [--wp latest] [--php 8.3] [--only desktop|editor|phone] [--port 9410] [--site URL]
//
// Run `npm run build` first. The script starts WordPress Playground in the language of LOCALE,
// installs the plugin zip, and builds each site as its owner would: a title, a theme that WordPress
// brings with colours of its own, a picture in the media library and one page with the scanner
// block. Then it takes, under OUT:
//   screenshot-1.png  2048 x 1280  a citrus shop: the page after a visitor chose a parcel's label
//   screenshot-2.png  2048 x 1440  an airline, or a concert in the other languages: its page in the
//                                  editor, with the block's settings
//   screenshot-3.png  780 x 1600   a cafe: the code of its menu card, read on a phone
// Everything on them is WordPress and the plugin. The codes read are held to the scenes.json of the
// scenes. The buttons of the scanner take the colours each site gives to its own buttons.
//
// sites.json holds the words and the colours of the sites in each language, and the end of the file
// names that the directory shows to its readers (screenshot-1-fr.png). --scenes takes a folder of
// photographs whose labels are in that language, with their scenes.json.
// --site takes the pictures on a WordPress that already runs, in that language and with the plugin, as
// `node test/wordpress.mjs --keep` leaves one. It is faster than Playground, for many languages.
// `npm run assets -- --screenshots build/screenshots/en_US` checks the English pictures and copies
// them to directory-assets/.
import { mkdirSync, readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { runCLI } from '@wp-playground/cli';
import { chromium } from 'playwright';
import { languageOf, readLanguage } from './languages.mjs';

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
const locale = option('--locale', 'en_US');
const out = resolve(option('--out', join(HERE, 'build', 'screenshots', locale)));
const only = option('--only', '');
const port = Number(option('--port', '9410'));

// The look of a site in sites.json, by the slugs of the theme's palette: its page and its text, its
// buttons with their label, and the ink of the text on the white card of the scanner.
const paletteOf = ({ page, text, button, label, ink }) => ({ base: page, contrast: text,
  'accent-1': label, 'accent-2': page, 'accent-3': button, 'accent-4': ink, 'accent-5': '#ffffff' });
const BUTTON = ['accent-3', 'accent-1'];
const words = JSON.parse(readFileSync(join(HERE, 'scripts', 'sites.json'), 'utf8'))[locale];
if (!words) throw new Error(`scripts/sites.json has no ${locale}`);
const SITES = ['desktop', 'editor', 'phone'].map((shot) => ({ shot, ...words[shot],
  colours: paletteOf(words[shot].look), button: BUTTON }));
// The setting the editor shows last, in the words of the plugin.
const language = languageOf(locale);
const CREDIT = 'Show a credit line';
const creditLabel = language ? readLanguage(language).texts[CREDIT] : CREDIT;
const fileOf = (number) => `screenshot-${number}${words.suffix && `-${words.suffix}`}.png`;
const THEME = 'twentytwentyfive';
const { scenes: known } = JSON.parse(readFileSync(join(scenes, 'scenes.json'), 'utf8'));
for (const own of SITES) {
  const scene = known.find(({ name }) => name === own.scene);
  if (!scene) throw new Error(`${scenes} has no scene ${own.scene}`);
  own.file = scene.image.file;
  own.picture = join(scenes, scene.image.file);
  own.expected = scene.codes.map(({ symbology, text }) => [symbology, text]).sort();
}

// The letters of these languages are set without tightening, and with more air between the lines, most
// of all for the signs over and under the letters of Thai, Hindi and Tamil.
const [tracking, leading] = /^(th|hi|ta)/.test(locale) ? ['0', '1.35']
  : /^(ja|ko|zh|ar|he)/.test(locale) ? ['0', '1.2'] : ['-0.035em', locale === 'vi' ? '1.15' : '1'];
const heading = (own, size) => `<!-- wp:heading {"level":1,"style":{"typography":{"fontSize":"${size}","fontWeight":"800","letterSpacing":"${tracking}","lineHeight":"${leading}"}}} -->
<h1 class="wp-block-heading" style="font-size:${size};font-weight:800;letter-spacing:${tracking};line-height:${leading}">${own.heading}</h1>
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

const running = option('--site', '');
const site = running ? { serverUrl: running } : await runCLI({ command: 'server', php: option('--php', '8.3'),
  wp: option('--wp', 'latest'), port, quiet: true, workers: 1,
  // Playground downloads the language pack itself: the site stays offline.
  ...(locale === 'en_US' ? {} : { blueprint: { steps: [{ step: 'setSiteLanguage', language: locale }] } }),
  'define-bool': { WP_HTTP_BLOCK_EXTERNAL: true } });
const base = String(site.serverUrl).replace(/\/$/, '');
const browser = await chromium.launch({ channel: 'chromium',
  args: ['--disable-features=PaintHolding'] });
const newContext = async (options) => {
  const context = await browser.newContext({ locale: locale.split('_').slice(0, 2).join('-'), ...options });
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
  // The theme keeps the system font when its own comes late, and the editor asks for it anew: the
  // files of the fonts are kept, and answer at once the second time.
  const fonts = new Map();
  await context.route('**/*.woff2', async (route) => {
    const url = route.request().url();
    if (!fonts.has(url)) fonts.set(url, await (await route.fetch()).body());
    await route.fulfill({ contentType: 'font/woff2', body: fonts.get(url) });
  });
  let page = await context.newPage();
  const open = async (path) => {
    await page.close();
    page = await context.newPage();
    page.on('dialog', (dialog) => { void dialog.accept(); });
    await page.goto(`${base}${path}`);
  };

  // The plugin, installed from its zip.
  await page.goto(`${base}/wp-login.php`);
  // WordPress moves the cursor to the first field a moment later, and would take a typed password there.
  await page.evaluate(() => {
    document.querySelector('#user_login').value = 'admin';
    document.querySelector('#user_pass').value = 'password';
  });
  await page.locator('#wp-submit').click();
  // The dashboard is enough once it is there: its news boxes can wait on a site without network.
  await page.locator('#wpadminbar').waitFor({ state: 'attached' });
  if (!running) {
    await open('/wp-admin/plugin-install.php?tab=upload');
    await page.locator('#pluginzip').setInputFiles(zip);
    await page.locator('#install-plugin-submit').click();
    const activate = page.locator('a[href*="action=activate"]').first();
    const link = new URL(await activate.getAttribute('href'), page.url());
    await open(link.href.slice(base.length));
  }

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
      // The public page brings the fonts of the theme first.
      await open(new URL(post.address).href.slice(base.length));
      await page.evaluate(() => Promise.all([...document.fonts].map((font) => font.load())));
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
      await page.getByText(creditLabel).first().waitFor();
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
      const themed = await canvas.locator('body').evaluate((body) => {
        const width = (family) => {
          const word = body.appendChild(document.createElement('span'));
          word.style.cssText = `position:absolute;font:40px ${family}`;
          word.textContent = 'Ondaluna';
          const { offsetWidth } = word;
          word.remove();
          return offsetWidth;
        };
        return width(`${getComputedStyle(body).fontFamily.split(',')[0]}, monospace`) !== width('monospace');
      });
      if (!themed) throw new Error('the editor shows the system font, not the one of the theme');
      // The canvas of the editor does not say its language, and the Chinese and Japanese letters are drawn
      // with the font of the machine. The picture has the letters of the language.
      const speaks = await page.evaluate(() => document.documentElement.lang);
      await canvas.locator('html').evaluate((html, lang) => { html.lang = lang; }, speaks);
      await canvas.locator('body').evaluate(() => window.scrollTo(0, 0));
      await page.waitForTimeout(1500);
      await shoot(page, fileOf(2));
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
    await shoot(visit, own.shot === 'phone' ? fileOf(3) : fileOf(1));
    await visitor.close();
  }
  await context.close();
} finally {
  await browser.close();
  await site[Symbol.asyncDispose]?.();
  await site.server?.close?.();
}
process.exit(0);
