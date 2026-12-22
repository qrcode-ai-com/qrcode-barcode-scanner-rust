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

export function translate(locale, key, values = {}) {
  const pattern = messages[resolveLocale(locale)][key] ?? messages.en[key];
  if (typeof pattern !== 'string') throw new Error('Missing translation ' + key);
  // One pass. Never interpret placeholders, markup or replacement syntax in runtime values.
  return pattern.replace(/\{(\w+)\}/g, (_, name) => String(values[name] ?? ''));
}
