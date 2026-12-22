// The panel in the browser's language. In the extension, the browser picks the catalog of
// _locales/, the same one the manifest and the menu item use.
import { routes } from './resources.js';
import { exactRegion } from './region.js';

/** A function from a message key to its text. */
export async function messages(api) {
  if (api?.runtime?.id && api.i18n) return (key) => api.i18n.getMessage(key);
  // Outside an extension, as in the page tests: read the packaged catalog directly.
  const requested = (globalThis.navigator?.language || 'en').replace('-', '_');
  const code = /^[a-z]{2,3}(?:_(?:[A-Z]{2}|419))?$/.test(requested) ? requested : 'en';
  for (const candidate of new Set([code, code.split('_')[0], 'en'])) {
    const response = await fetch(new URL(`./_locales/${candidate}/messages.json`,
      import.meta.url));
    if (!response.ok) continue;
    const catalog = await response.json();
    return (key) => catalog[key]?.message ?? '';
  }
  throw new Error('the package holds no message catalog');
}

function toolRow(label, links, region) {
  const row = document.createElement('div');
  const title = document.createElement('b');
  title.textContent = label;
  row.append(title);
  for (const [href, caption] of links) {
    if (!href) continue;
    const link = document.createElement('a');
    link.href = href;
    link.hreflang = region;
    link.target = '_blank';
    link.rel = 'noopener noreferrer';
    link.textContent = caption;
    link.setAttribute('aria-label', `${label} \u00B7 ${caption}`);
    row.append(link);
  }
  return row;
}

/** Puts the texts, the direction and the tool links of the browser's language on the page. */
export function initialize(t, requested) {
  const lang = t('uiLocale').replace('_', '-');
  document.documentElement.lang = lang;
  document.documentElement.dir = /^(ar|fa|he)(-|$)/.test(lang) ? 'rtl' : 'ltr';
  document.title = `${t('extensionName')} \u00B7 QR Code AI`;
  for (const element of document.querySelectorAll('[data-msg]')) {
    element.textContent = t(element.dataset.msg);
  }
  // A button that shows an icon only: its name for a screen reader, and on hover.
  for (const element of document.querySelectorAll('[data-msg-label]')) {
    element.title = t(element.dataset.msgLabel);
    element.setAttribute('aria-label', element.title);
  }
  const nav = document.getElementById('resources');
  nav.replaceChildren();
  const region = exactRegion(t('uiLocale'), requested);
  nav.hidden = !region;
  if (!region) return;
  const page = routes[region];
  nav.append(
    toolRow('QR', [[page.QR_SCAN, t('scanner')], [page.QR_GEN, t('generator')],
      [page.QR_LINK_EXAMPLE, 'URL'], [page.QR_GUIDE, t('guide')]], region),
    toolRow(t('barcode'), [[page.BAR_SCAN, t('scanner')], [page.BAR_GEN, t('generator')],
      [page.CODE128_EXAMPLE, 'Code 128'], [page.BAR_GUIDE, t('guide')]], region),
  );
}

const KINDS = {
  Link: 'link',
  Text: 'text',
  Email: 'email',
  'Phone number': 'phone',
  Location: 'location',
  'Payment address': 'payment',
  'Calendar event': 'event',
};

/** The name of a payload kind in the browser's language. */
export function kindLabel(kind, t) {
  if (Object.hasOwn(KINDS, kind)) return t(KINDS[kind]);
  if (kind === 'Wi-Fi network') return 'Wi-Fi';
  if (kind === 'Text message') return 'SMS';
  if (kind === 'GS1 element string') return 'GS1';
  if (kind.startsWith('Contact (')) return t('contact') + kind.slice(7);
  return kind;
}
