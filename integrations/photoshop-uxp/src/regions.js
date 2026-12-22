// SPDX-License-Identifier: MIT
// The QR Code AI pages the panel links to, in the reader's region. The data is the regional site
// matrix of the Adobe Express add-on, shared so that both panels offer the same pages: a region
// whose pages are not all available has no entry, and the panel then shows no link.
import { choices, defaults, regionalTools } from '../../adobe-express/src/regions-data.js';
import { resolveLocale } from './i18n.js';

/** The site region of a locale tag, or null. A region the site does not have is never replaced. */
export function matchRegion(input) {
  const [tag, ...parts] = String(input ?? '').trim().replace(/_/g, '-').split('-');
  const language = tag.toLowerCase() === 'nb' ? 'no' : tag.toLowerCase();
  const country = parts.find((part) => /^[a-z]{2}$/i.test(part));
  const traditional = language === 'zh' && parts.some((part) => /^hant$/i.test(part));
  const region = country ? `${language}-${country.toUpperCase()}`
    : traditional ? 'zh-TW'
      : Object.prototype.hasOwnProperty.call(defaults, language) ? defaults[language] : null;
  return choices.includes(region) ? region : null;
}

/**
 * The links for the chosen language, `auto` or one of the panel's languages. Photoshop's own region
 * is kept when it speaks that language: French chosen in a Canadian Photoshop gives fr-CA.
 */
export function webTools(choice, hostLocale) {
  const own = choice === 'auto' || resolveLocale(hostLocale) === choice ? matchRegion(hostLocale) : null;
  const region = own ?? (choice === 'auto' ? null : matchRegion(choice));
  return { region, links: regionalTools[region] ?? [] };
}
