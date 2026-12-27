// The store texts, and the Firefox Add-ons metadata built from them.
//
// texts.md is the one copy of every English store text: each field is the first ```text block
// after its heading. chromium-translations.json and firefox-translations.json hold the other
// languages. build.mjs writes build/amo-metadata.json from them for `web-ext sign
// --amo-metadata`, and store-forms.mjs the folder to upload for each store.
import { existsSync, readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { routes } from '../src/resources.js';

const HERE = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const SITE = 'https://qrcode-ai.com/en-US';

export const LIMITS = { name: 45, short: 132, firefoxName: 50, summary: 250, longMin: 250,
  longMax: 10000 };
/**
 * The nine pages of QR Code AI that every store text gives, in the language of the text: the two
 * scanners, their phone apps, the two generators, the two sets of guides and the home page.
 * `region` is one of the site's (src/resources.js). The two guides of this extension exist in
 * English only, so another language gives the page that lists its own guides.
 */
export function ninePages(region) {
  const { QR_SCAN, BAR_SCAN, QR_GEN, BAR_GEN } = routes[region];
  const guides = region.startsWith('en-') ? [routes['en-US'].QR_GUIDE, routes['en-US'].BAR_GUIDE]
    : [`${QR_SCAN}/integrations`, `${BAR_SCAN}/integrations`];
  return [QR_SCAN, BAR_SCAN, `${QR_SCAN}/app`, `${BAR_SCAN}/app`, QR_GEN, BAR_GEN, ...guides,
    `https://qrcode-ai.com/${region}`];
}
/** Firefox shows links behind words, so its texts add the two codes of the first picture. */
export function firefoxPages(region) {
  return [...ninePages(region), routes[region].QR_LINK_EXAMPLE, routes[region].CODE128_EXAMPLE];
}
export const SUPPORT_EMAIL = 'contact@qrcode-ai.com';
export const ADDRESSES = {
  website: `${SITE}/qr-code-scanner/integrations/browser-extension`,
  privacy: 'https://qrcode-ai-com.github.io/privacy/',
  terms: 'https://qrcode-ai-com.github.io/terms/',
  support: 'https://qrcode-ai-com.github.io/support/',
};
const FIELDS = {
  name: 'Name',
  short: 'Short description',
  long: 'Long description',
  singlePurpose: 'Single purpose',
  contextMenus: 'contextMenus',
  activeTab: 'activeTab',
  hostPermissions: 'Optional host permissions',
  remoteCode: 'Remote code',
  reviewerNotes: 'Notes for reviewers',
  firefoxPermissions: 'Permissions, for Firefox reviewers',
  summary: 'Summary for Firefox Add-ons',
  firefoxDescription: 'Description for Firefox Add-ons',
  developerComments: 'Developer comments',
  firefoxPrivacy: 'Privacy policy for Firefox Add-ons',
  releaseNotes: 'Release notes',
};

/** The first ```text block after the heading `title`, at any level from ## to ####. */
function field(markdown, title) {
  const heading = markdown.split('\n').findIndex((line) => /^#{2,4} /.test(line)
    && line.replace(/^#+ /, '') === title);
  if (heading < 0) throw new Error(`listing/texts.md has no heading "${title}"`);
  const after = markdown.split('\n').slice(heading + 1).join('\n');
  const block = /^```text\n([\s\S]*?)\n```$/m.exec(after);
  if (!block) throw new Error(`listing/texts.md has no text block under "${title}"`);
  return block[1];
}

export function listingTexts(root = HERE) {
  const markdown = readFileSync(join(root, 'listing', 'texts.md'), 'utf8');
  return Object.fromEntries(Object.entries(FIELDS)
    .map(([key, title]) => [key, field(markdown, title)]));
}

/** The notes for the reviewers of Firefox Add-ons, whose package holds other permissions. */
export function firefoxReviewerNotes(texts) {
  const paragraphs = texts.reviewerNotes.split('\n\n');
  const at = paragraphs.findIndex((text) => text.startsWith('Permissions: '));
  if (at < 0) throw new Error('the notes for reviewers have no paragraph on permissions');
  return paragraphs.with(at, texts.firefoxPermissions).join('\n\n');
}

/** The Firefox Add-ons texts by language of that store, English first. */
export function firefoxListings(texts, root = HERE) {
  const others = JSON.parse(readFileSync(join(root, 'listing', 'firefox-translations.json'),
    'utf8'));
  return {
    'en-US': {
      name: texts.name,
      summary: texts.summary,
      description: texts.firefoxDescription,
      developer_comments: texts.developerComments,
      privacy_policy: texts.firefoxPrivacy,
      release_notes: texts.releaseNotes,
    },
    ...others,
  };
}

const BROWSERS = {
  chrome: { browser: 'Google Chrome', short: 'Chrome' },
  edge: { browser: 'Microsoft Edge', short: 'Edge' },
};

/**
 * The Chrome Web Store or Edge texts by catalog of src/_locales, English first. The name and the
 * summary are the catalog's, which the store reads in the package itself.
 */
export function chromiumListings(texts, target, root = HERE) {
  const names = BROWSERS[target];
  if (!names) throw new Error(`no Chromium store for ${target}`);
  const catalog = (code) => {
    const path = join(root, 'src', '_locales', code, 'messages.json');
    if (!existsSync(path)) throw new Error(`no catalog for ${code}`);
    const messages = JSON.parse(readFileSync(path, 'utf8'));
    return { name: messages.extensionName.message, summary: messages.extensionDescription.message };
  };
  const english = { language: 'English', region: 'en-US', description: texts.long };
  const others = JSON.parse(readFileSync(join(root, 'listing', 'chromium-translations.json'),
    'utf8'));
  return Object.fromEntries(Object.entries({
    en: english, en_US: { ...english, language: 'English (United States)' }, ...others,
  }).map(([code, entry]) => {
    const description = typeof entry.description === 'string' ? entry.description
      : entry.description[target];
    return [code, { language: entry.language, region: entry.region, ...catalog(code),
      description: description.replaceAll('{browser}', names.browser)
        .replaceAll('{short}', names.short) }];
  }));
}

/** One field of every Firefox language, in the shape of the Firefox Add-ons API. */
const byLanguage = (listings, key) => Object.fromEntries(Object.entries(listings)
  .map(([language, entry]) => [language, entry[key]]));

/**
 * The add-on body of the Firefox Add-ons API v5, without the upload, as `web-ext sign
 * --amo-metadata` takes it. The license is custom: the add-on is MIT and its engine MIT AND
 * Apache-2.0 AND ISC, which no single preset states. The homepage and the support page are left out: the
 * public listing already holds them for each language, and a field left out keeps its value.
 */
export function amoMetadata(texts, listings, { license, scanner }) {
  const text = `This add-on is under the MIT License below, and the scanner engine it bundles under MIT AND \
Apache-2.0 AND ISC.

The extension's own files (manifest.json, the scripts, the style sheet and the page beside it, and \
the message catalogs of _locales/) are project-authored source. The palm logo in icons/ identifies \
QR Code AI and remains the publisher's brand asset.

The files in vendor/qrcode-barcode-scanner-wasm/ are copied unchanged from the npm package \
${scanner.name} ${scanner.version}, published under MIT AND Apache-2.0 AND ISC: MIT for its \
project-authored source (vendor/qrcode-barcode-scanner-wasm/LICENSE in the add-on), Apache-2.0 for \
the GS1 Barcode Syntax Dictionary it holds, the tables and checks generated or rewritten from it, \
and the parts of its reader derived from rxing, a Rust port of ZXing \
(vendor/qrcode-barcode-scanner-wasm/LICENSE-APACHE-2.0, with the notices in NOTICE and \
THIRD-PARTY.md beside it). Its search for QR Code grids derives from rqrr and quirc, whose MIT and \
ISC notices are in the same THIRD-PARTY.md. The \
engine source is https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust at tag \
v${scanner.version} (revision ${scanner.source_revision}).

${license.trimEnd()}
`;
  return {
    categories: { firefox: ['photos-music-videos', 'privacy-security'] },
    // No name and no summary: a change of either keeps an add-on younger than 90 days out of the
    // search engines for 7 more days, and a field left out keeps its value. Until 7 March 2027.
    description: byLanguage(listings, 'description'),
    developer_comments: byLanguage(listings, 'developer_comments'),
    privacy_policy: byLanguage(listings, 'privacy_policy'),
    support_email: { 'en-US': SUPPORT_EMAIL },
    tags: ['privacy', 'security'],
    requires_payment: false,
    is_experimental: false,
    version: {
      release_notes: byLanguage(listings, 'release_notes'),
      approval_notes: firefoxReviewerNotes(texts),
      custom_license: {
        name: { 'en-US': 'MIT, with the scanner engine under MIT AND Apache-2.0 AND ISC' },
        text: { 'en-US': text },
      },
    },
  };
}
