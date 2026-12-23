// SPDX-License-Identifier: MIT
// The panel's languages. UXP does not document Intl, so tags are read without it.
import en from './locales/en.json' with { type: 'json' };
import de from './locales/de.json' with { type: 'json' };
import fr from './locales/fr.json' with { type: 'json' };
import ja from './locales/ja.json' with { type: 'json' };
import ko from './locales/ko.json' with { type: 'json' };
import es from './locales/es.json' with { type: 'json' };
import zhCN from './locales/zh-CN.json' with { type: 'json' };
import ptBR from './locales/pt-BR.json' with { type: 'json' };
import it from './locales/it.json' with { type: 'json' };
import ru from './locales/ru.json' with { type: 'json' };
import cs from './locales/cs.json' with { type: 'json' };
import da from './locales/da.json' with { type: 'json' };
import fi from './locales/fi.json' with { type: 'json' };
import nb from './locales/nb.json' with { type: 'json' };
import nl from './locales/nl.json' with { type: 'json' };
import pl from './locales/pl.json' with { type: 'json' };
import sv from './locales/sv.json' with { type: 'json' };
import tr from './locales/tr.json' with { type: 'json' };
import uk from './locales/uk.json' with { type: 'json' };
import zhTW from './locales/zh-TW.json' with { type: 'json' };
import hu from './locales/hu.json' with { type: 'json' };
import ar from './locales/ar.json' with { type: 'json' };
import he from './locales/he.json' with { type: 'json' };

export const locales = {
  'en': en,
  'de': de,
  'fr': fr,
  'ja': ja,
  'ko': ko,
  'es': es,
  'zh-CN': zhCN,
  'pt-BR': ptBR,
  'it': it,
  'ru': ru,
  'cs': cs,
  'da': da,
  'fi': fi,
  'nb': nb,
  'nl': nl,
  'pl': pl,
  'sv': sv,
  'tr': tr,
  'uk': uk,
  'zh-TW': zhTW,
  'hu': hu,
  'ar': ar,
  'he': he,
};

/** Photoshop reports values such as en_US. Also accept BCP 47 tags and script subtags. */
export function resolveLocale(input) {
  const tag = String(input ?? '').trim().toLowerCase().replace(/_/g, '-');
  const [language, ...parts] = tag.split('-');
  if (language === 'zh') {
    if (parts.includes('hans')) return 'zh-CN';
    return parts.some((part) => ['hant', 'tw', 'hk', 'mo'].includes(part)) ? 'zh-TW' : 'zh-CN';
  }
  if (language === 'pt') return 'pt-BR';
  if (language === 'no' || language === 'nn') return 'nb';
  return Object.prototype.hasOwnProperty.call(locales, language) ? language : 'en';
}

/** The plural form of a whole number from 1 in one of the panel's languages, without Intl. */
export function pluralForm(locale, count) {
  const ten = count % 10;
  const hundred = count % 100;
  switch (locale) {
    case 'ja': case 'ko': case 'zh-CN': case 'zh-TW': return 'other';
    case 'ru': case 'uk':
      if (ten === 1 && hundred !== 11) return 'one';
      return ten >= 2 && ten <= 4 && (hundred < 12 || hundred > 14) ? 'few' : 'many';
    case 'pl':
      if (count === 1) return 'one';
      return ten >= 2 && ten <= 4 && (hundred < 12 || hundred > 14) ? 'few' : 'many';
    case 'cs': return count === 1 ? 'one' : count >= 2 && count <= 4 ? 'few' : 'other';
    case 'he': return count === 1 ? 'one' : count === 2 ? 'two' : 'other';
    case 'ar':
      if (count === 1) return 'one';
      if (count === 2) return 'two';
      if (hundred >= 3 && hundred <= 10) return 'few';
      return hundred >= 11 ? 'many' : 'other';
    default: return count === 1 ? 'one' : 'other';
  }
}

export function translate(locale, key, values = {}) {
  const entry = locales[locale]?.[key] ?? en[key];
  const template = entry && typeof entry === 'object' ? entry[pluralForm(locale, values.count)] : entry;
  if (typeof template !== 'string') throw new Error('Unknown translation key ' + key);
  // A callback preserves literal dollar signs and braces in error details.
  return template.replace(/\{(\w+)\}/g, (_, name) => String(values[name] ?? ''));
}

/** The direction of the panel's own sentences. */
export function direction(locale) {
  return locale === 'ar' || locale === 'he' ? 'rtl' : 'ltr';
}

// Hebrew, Arabic and their presentation forms, met before any other letter.
const RTL_FIRST = /^[^A-Za-z\u00c0-\u0590\u0900-\ufb1c\ufe00-\ufe6f\ufefd-\uffff]*[\u0591-\u08ff\ufb1d-\ufdfd\ufe70-\ufefc]/;

/** The direction of a text the panel did not write, such as a decoded value or a file name. */
export function textDirection(text) {
  return RTL_FIRST.test(text) ? 'rtl' : 'ltr';
}

/** A size reads from left to right in every language: the mark keeps width before height. */
export function pixelSize(locale, width, height) {
  return `${direction(locale) === 'rtl' ? '\u200e' : ''}${width} × ${height} px`;
}
