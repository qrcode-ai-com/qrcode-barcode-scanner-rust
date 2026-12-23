// SPDX-License-Identifier: MIT
// The display languages of the extension: those of the language packs that Microsoft maintains for
// VS Code (https://code.visualstudio.com/docs/configure/locales), with their codes. For each one,
// package.nls.<code>.json holds the texts of package.json, and l10n/bundle.l10n.<code>.json those of
// the program, by their English text. package.nls.json is the English of package.json.
import { readdirSync } from 'node:fs';
import { join } from 'node:path';

export const LANGUAGES = ['cs', 'de', 'es', 'fr', 'it', 'ja', 'ko', 'pl', 'pt-br', 'ru', 'tr', 'zh-cn', 'zh-tw'];

/** The language files of the extension in FOLDER, as they are named in the VSIX. */
export function languageFiles(folder) {
  return [
    ...readdirSync(folder).filter((name) => /^package\.nls(\.[a-z-]+)?\.json$/.test(name)),
    ...readdirSync(join(folder, 'l10n')).map((name) => `l10n/${name}`),
  ].sort();
}
