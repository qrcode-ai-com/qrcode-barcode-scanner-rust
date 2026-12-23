// Which regional pages of qrcode-ai.com the panel may link to. Everything is decided in the
// browser: no request is made and nothing is sent.
import { regions, routes } from './resources.js';

// The six pages every region has. English also has the two guides of this extension.
export const TOOLS = ['QR_SCAN', 'BAR_SCAN', 'QR_GEN', 'BAR_GEN', 'QR_LINK_EXAMPLE',
  'CODE128_EXAMPLE'];

/**
 * The language of the browser's own interface. The message catalog alone does not tell: a browser
 * in a language this extension has no catalog for shows the English one. Outside an extension, as
 * in the page tests, the browser's language stands in for it.
 */
export function uiLanguage(api) {
  if (!api?.runtime?.id) return globalThis.navigator?.language;
  try { return api.i18n.getUILanguage(); } catch { return undefined; }
}

function locale(tag) {
  if (typeof tag !== 'string' || !tag) return null;
  try {
    // The site publishes Norwegian Bokmål as no-NO. Nynorsk is another language.
    return new Intl.Locale(tag.replaceAll('_', '-').replace(/^nb(?=-|$)/i, 'no'));
  } catch { return null; }
}

/**
 * The region whose pages are in the browser's language, which is also the one on screen, or null.
 * It is the browser's own region when the site has it, else the one the catalog stands for: Swiss
 * French opens the pages of France. A page in another language is never offered: no link then.
 */
export function exactRegion(catalog, requested) {
  const ui = locale(requested);
  const text = locale(catalog);
  if (!ui || !text || ui.language !== text.language) return null;
  const key = text.baseName.replaceAll('-', '_');
  if (!Object.hasOwn(regions, key)) return null;
  const own = `${ui.language}-${ui.region}`;
  // Firefox shows the Spanish catalog in Latin America too, where the Mexican pages are closer.
  const catalogRegion = key === 'es' && ui.region && ui.region !== 'ES' ? regions.es_419
    : regions[key];
  const region = Object.hasOwn(routes, own) ? own : catalogRegion;
  if (!region || !Object.hasOwn(routes, region)) return null;
  const script = locale(region).maximize().script;
  if (ui.maximize().script !== script || text.maximize().script !== script) return null;
  const links = TOOLS.map((tool) => routes[region][tool]);
  if (new Set(links).size !== TOOLS.length) return null;
  const site = `https://qrcode-ai.com/${region}/`;
  if (!links.every((url) => typeof url === 'string' && url.startsWith(site))) return null;
  return region;
}
