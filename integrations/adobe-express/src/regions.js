// SPDX-License-Identifier: MIT
import { regionalTools, choices, defaults } from './regions-data.js';

// Only bare language tags have a documented default. Retain the host region
// independently of the shorter language code used for translating the UI.
export function matchRegion(raw) {
  try {
    if (typeof raw !== 'string' || !raw) return null;
    const tag = new Intl.Locale(raw.replaceAll('_', '-'));
    const language = tag.language === 'nb' ? 'no' : tag.language;
    const requested = tag.region ? language + '-' + tag.region
      : language === 'zh' && tag.script === 'Hant' ? 'zh-TW' : defaults[language];
    if (!choices.includes(requested)) return null;
    // The site's Serbian pages use the Latin alphabet.
    const script = requested === 'sr-RS' ? 'Latn' : new Intl.Locale(requested).maximize().script;
    if (tag.script && tag.script !== script) return null;
    return requested;
  } catch {
    return null;
  }
}

export function populateChoices(selector) {
  for (const code of choices) {
    const option = document.createElement('option');
    option.value = code;
    option.lang = code;
    option.dir = 'auto';
    option.textContent = new Intl.DisplayNames([code], { type: 'language', languageDisplay: 'standard' }).of(code);
    selector.append(option);
  }
}

export function updateTools(raw) {
  const block = document.getElementById('web-tools');
  const list = block.querySelector('ul');
  const summary = block.querySelector('summary');
  const region = matchRegion(raw);
  block.hidden = true;
  list.replaceChildren();
  summary.textContent = '';
  block.removeAttribute('lang');
  const rows = region && regionalTools[region];
  if (!rows) {
    block.open = false;
    return;
  }
  block.lang = region;
  const name = new Intl.DisplayNames([region], { type: 'language', languageDisplay: 'standard' }).of(region);
  summary.textContent = 'QR Code AI · ' + name;
  for (const [label, url] of rows) {
    const item = document.createElement('li');
    const link = document.createElement('a');
    link.textContent = label;
    link.href = url;
    link.target = '_blank';
    link.rel = 'noopener noreferrer';
    item.append(link);
    list.append(item);
  }
  block.hidden = false;
}
