// SPDX-License-Identifier: MIT
// The language of the plugin is the language of the app, chosen in its settings.
import { getLanguage, requireApiVersion } from 'obsidian';
import { ENGLISH, TRANSLATIONS, type TextKey } from './texts';

/** The code Obsidian gives its language, such as `fr` or `pt-BR`. */
export function appLanguage(): string {
  // getLanguage() came with Obsidian 1.8.7 and reads this entry. Older versions, down to the
  // manifest's minAppVersion, only have the entry, which is absent while the app is in English.
  if (requireApiVersion('1.8.7')) return getLanguage();
  return window.localStorage.getItem('language') ?? 'en';
}

/** The text of KEY in the app's language, or in English, with VALUES in its placeholders. */
export function t(key: TextKey, ...values: string[]): string {
  const language = appLanguage();
  const texts = TRANSLATIONS[language] ?? TRANSLATIONS[language.split('-')[0]] ?? ENGLISH;
  return texts[key].replace(/\{(\d)\}/g, (_, index: string) => values[Number(index)]);
}

/** Sentences one after the other. Chinese and Japanese put no space after their full stop. */
export function sentences(...parts: string[]): string {
  return parts.join(' ').replace(/。 /g, '。');
}
