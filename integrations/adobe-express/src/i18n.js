// SPDX-License-Identifier: MIT
import { messages } from './messages.js';

export const languages = Object.keys(messages);
export function resolveLocale(value) {
  try {
    const tag = new Intl.Locale(String(value).replaceAll('_', '-'));
    if (tag.language === 'zh') return tag.maximize().script === 'Hant' ? 'zh-TW' : 'zh-CN';
    if (tag.language === 'pt') return tag.region === 'PT' ? 'pt-PT' : 'pt-BR';
    if (tag.language === 'nb' || tag.language === 'nn') return 'no';
    return Object.hasOwn(messages, tag.language) ? tag.language : 'en';
  } catch {
    return 'en';
  }
}

/** A number as the panel's language writes it, with the digits 0 to 9 that every dictionary uses. */
export function formatNumber(locale, value, options = {}) {
  return new Intl.NumberFormat(resolveLocale(locale), { numberingSystem: 'latn', ...options }).format(value);
}

/** An amount with its unit, such as 32 MB, or 32 Mo in French. */
export function formatAmount(locale, value, unit, { digits = 0, display = 'short' } = {}) {
  return formatNumber(locale, value, { style: 'unit', unit, unitDisplay: display, maximumFractionDigits: digits });
}

export function translate(locale, key, values = {}) {
  const pattern = messages[resolveLocale(locale)][key] ?? messages.en[key];
  if (typeof pattern !== 'string') throw new Error('Missing translation ' + key);
  // One pass. Never interpret placeholders, markup or replacement syntax in runtime values.
  return pattern.replace(/\{(\w+)\}/g, (_, name) => String(values[name] ?? ''));
}
