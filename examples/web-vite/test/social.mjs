// The picture that a shared link shows, 1200 x 630: the page's name, its title, a picture and what
// was read in it, large enough for a small preview. The menu, the gallery and the settings are left
// out. page.mjs takes the English one and languages.mjs one for each other language; the committed
// ones are in public/.
import { lastScan } from '../../test/page-checks.mjs';

const STYLE = `
  #menu, .menu-button, .language-button, .choose, .gallery, .profile, .more-of-the-scan, .reading, footer, .quality, #summary { display: none !important; }
  :root { --stage: 24.75rem; }
  .lit-by-picture { min-height: 100vh; }
  .site, main { max-width: none; padding-inline: 3rem; }
  .site { padding-block: 1.75rem 0; }
  .brand { font-size: 1.25rem; } .brand span span { font-size: 1.0625rem; } .brand img { width: 3.25rem; height: 3.25rem; }
  .intro { padding-block: 0.75rem 1.125rem; } .intro p { display: none; }
  h1 { font-size: 3.375rem !important; white-space: nowrap; }
  .scanner { grid-template: "stage result" auto / calc(var(--stage) * 1.5) minmax(0, 1fr); }
  .cards { margin-top: 0; gap: 1rem; } .card { padding: 1.25rem; } .card h3 { font-size: 1.375rem; } .symbology { font-size: 1.0625rem; }
  .value { font-size: 1.375rem; } .card .button { font-size: 1.125rem; }`;

export async function socialCard(browser, url, path) {
  const context = await browser.newContext({ viewport: { width: 1200, height: 630 }, colorScheme: 'light', reducedMotion: 'reduce' });
  const page = await context.newPage();
  await page.goto(url);
  await lastScan(page, 0);
  await page.addStyleTag({ content: STYLE });
  // A long title is set smaller, on one line.
  await page.evaluate(() => {
    const title = document.querySelector('h1');
    const room = title.parentElement.clientWidth;
    const range = document.createRange();
    range.selectNodeContents(title);
    for (let size = 54; range.getBoundingClientRect().width > room && size > 30; size -= 1) title.style.setProperty('font-size', `${size}px`, 'important');
  });
  await page.waitForTimeout(300);
  await page.screenshot({ path, type: 'jpeg', quality: 90 });
  await context.close();
}
