// SPDX-License-Identifier: MIT
// The QR Code AI pages the panel links to, in the reader's region. The data and the rule are the
// ones of the Adobe Express add-on, shared so that both panels offer the same pages.
import { pagesRegion, regionalTools } from '../../adobe-express/src/regions-data.js';
import { resolveLocale } from './i18n.js';

/**
 * The links for the chosen language, `auto` or one of the panel's languages. Photoshop's own region
 * is kept when it speaks that language: French chosen in a Canadian Photoshop gives fr-CA.
 */
export function webTools(choice, hostLocale) {
  const speaks = choice === 'auto' || resolveLocale(hostLocale) === choice;
  const region = pagesRegion(speaks ? hostLocale : choice);
  return { region, links: regionalTools[region] };
}
