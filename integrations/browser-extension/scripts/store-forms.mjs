// The folder to upload for each store: every file, text and answer its form asks for.
//
//   node scripts/store-forms.mjs [--build build] [--out build/store-forms] [--images DIR]
//
// Run `npm run build` first. Writes, under OUT:
//   chrome/ edge/      FIELDS.md (each field of the form, in order), the package, images/,
//                      descriptions/<language>.txt and languages.csv
//   firefox/           FIELDS.md, the add-on, the source package, amo-metadata.json, images/ and
//                      texts/<language>.md
//   SHA256SUMS         every file above
// DIR holds one folder of pictures per language, named like its catalog (DIR/fr/), as
// `npm run store-images -- --language CODE` writes them. Chrome and Edge show them in that language; a
// language without a folder shows the English ones.
// Nothing is uploaded: the store accounts, their agreements and the submit buttons are the
// publisher's. listing/*.md give the reasons and the store pages each answer was read on.
import { createHash } from 'node:crypto';
import {
  copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync,
} from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  ADDRESSES, SUPPORT_EMAIL, chromiumListings, firefoxListings, firefoxReviewerNotes, listingTexts,
} from './listing.mjs';

const HERE = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const own = JSON.parse(readFileSync(join(HERE, 'package.json'), 'utf8'));
const option = (name, fallback) => {
  const index = process.argv.indexOf(name);
  return index >= 0 && process.argv[index + 1] ? process.argv[index + 1] : fallback;
};
const build = resolve(option('--build', join(HERE, 'build')));
const out = resolve(option('--out', join(HERE, 'build', 'store-forms')));
const localized = option('--images', null);

const SCREENSHOTS = [
  ['screenshot-1-scan-1280x800.png', 'A parcel label read in the scanner tab: a QR code and a Code '
    + '128 barcode, outlined on the picture, each with its format and exact text'],
  ['screenshot-2-popup-1280x800.png', 'The toolbar popup over a concert page: the link in the QR '
    + 'code of the poster, with its site in bold, shown before it is opened'],
  ['screenshot-3-menu-1280x800.png', 'The tab that "Scan this image" opens: the link in the QR code '
    + 'of a cafe menu card, and the site the image comes from'],
  ['screenshot-4-report-1280x800.png', 'Five formats in one picture of a market stall: QR Code, Data '
    + 'Matrix, Aztec, EAN-13 and Code 128, each outlined and listed'],
];
const SMALL_TILE = 'promo-small-440x280.png';
const LARGE_TILE = 'promo-marquee-1400x560.png';
/**
 * The search terms of Edge, by catalog. The name already holds "QR Code", "Barcode" and "Scanner":
 * the terms add the words it lacks. At most seven terms of 30 characters and 21 words in all.
 */
export const EDGE_SEARCH_TERMS = JSON.parse(readFileSync(join(HERE, 'listing',
  'edge-search-terms.json'), 'utf8'));
/** The languages to fill first, when the texts are pasted by hand. */
const FIRST = ['en', 'en_US', 'en_GB', 'es', 'es_419', 'pt_BR', 'de', 'fr', 'ja', 'ko', 'it', 'ru',
  'pl', 'tr', 'nl', 'zh_TW', 'zh_CN', 'id', 'vi', 'hi', 'ar'];

const texts = listingTexts();
const block = (text) => `\`\`\`text\n${text}\n\`\`\``;
const file = (...parts) => {
  const path = join(out, ...parts);
  mkdirSync(dirname(path), { recursive: true });
  return path;
};
const write = (text, ...parts) => writeFileSync(file(...parts), text);
const archive = (target) => `qrcode-barcode-scanner-${target}-${own.version}.zip`;
const cell = (value) => (/[",\n]/.test(value) ? `"${value.replaceAll('"', '""')}"` : value);
const csv = (rows) => rows.map((row) => `${row.map(cell).join(',')}\n`).join('');

function images(store, names) {
  for (const [name, from] of names) {
    copyFileSync(join(HERE, 'listing', from), file(store, 'images', name));
  }
}
const pictures = [...SCREENSHOTS.map(([name]) => name), SMALL_TILE, LARGE_TILE]
  .map((name) => [name, `images/${name}`]);
const screenshotList = SCREENSHOTS.map(([name, what], index) =>
  `${index + 1}. \`images/${name}\`: ${what}.`).join('\n');

const names = (codes) => codes.map((code) => `\`${code}\``).join(', ');

/** The answers Chrome and Edge ask for in the same words, or nearly. */
const privacyAnswers = `**Single purpose**

${block(texts.singlePurpose)}

**Permission justification: \`contextMenus\`**

${block(texts.contextMenus)}

**Permission justification: \`activeTab\`**

${block(texts.activeTab)}

**Permission justification: host permissions** (\`https://*/*\`, \`http://*/*\`, optional)

${block(texts.hostPermissions)}

**Remote code:** choose **No, I am not using remote code**. If a field asks why:

${block(texts.remoteCode)}

**Data usage:** tick **Website content** only (images of a web page), because the extension reads
the image the user clicks, inside the browser. Leave every other type empty. Then tick the
statements that certify the use: they are all true, since nothing is collected, sold, transferred
or used for another purpose.

**Privacy policy URL:** \`${ADDRESSES.privacy}\``;

function descriptions(store) {
  const listings = chromiumListings(texts, store);
  const rows = [['code', 'language', 'tool links', 'name', 'summary', 'description file', 'pictures',
    ...(store === 'edge' ? ['search terms'] : [])]];
  const shown = [];
  for (const [code, entry] of Object.entries(listings)) {
    write(`${entry.description}\n`, store, 'descriptions', `${code}.txt`);
    const pictured = localized && existsSync(join(localized, code));
    if (pictured) {
      shown.push(code);
      for (const [name] of pictures) {
        copyFileSync(join(localized, code, name), file(store, 'images', code, name));
      }
    }
    rows.push([code, entry.language, entry.region ?? 'en-US (English)', entry.name, entry.summary,
      `descriptions/${code}.txt`, pictured ? `images/${code}/` : 'images/',
      ...(store === 'edge' ? [(EDGE_SEARCH_TERMS[code] ?? EDGE_SEARCH_TERMS.en).join('; ')] : [])]);
  }
  write(csv(rows), store, 'languages.csv');
  const without = Object.entries(listings).filter(([, entry]) => !entry.region)
    .map(([code]) => code);
  return `The package holds ${rows.length - 1} languages. The store reads the name and the summary of each
one from the package; only the description is typed. Choose a language in the form, then paste
\`descriptions/<code>.txt\`. \`languages.csv\` names each code. ${without.length} languages have no pages on
qrcode-ai.com, so their text gives the English page and says it is in English: ${names(without)}.

${shown.length === 0 ? '' : `These languages have their own pictures, with the words, the prices and the QR codes of their
country, in \`images/<code>/\`: ${names(shown.filter((code) => !without.includes(code)))}. Upload the same six files there.
${shown.some((code) => without.includes(code)) ? `Those of ${names(shown.filter((code) => without.includes(code)))} show the extension in their language, over the English pages.
` : ''}
`}If you paste by hand, start with these ${FIRST.length}: ${names(FIRST)}.`;
}

function chrome() {
  copyFileSync(join(build, archive('chrome')), file('chrome', archive('chrome')));
  images('chrome', [['icon-128.png', 'assets/icon-128.png'], ...pictures]);
  const languages = descriptions('chrome');
  write(`# Chrome Web Store · ${texts.name} ${own.version}

Dashboard: <https://chrome.google.com/webstore/devconsole>. The fields follow the form's tabs.

## Package

Upload \`${archive('chrome')}\`.

## Store listing

- **Description, English:** \`descriptions/en.txt\`
- **Category:** Tools
- **Language:** English
- **Store icon:** \`images/icon-128.png\` (128 × 128)
- **Screenshots** (1280 × 800, in this order):

${screenshotList}

- **Small promo tile:** \`images/${SMALL_TILE}\` (440 × 280)
- **Marquee promo tile:** \`images/${LARGE_TILE}\` (1400 × 560)
- **Promo video:** empty
- **Official URL:** qrcode-ai.com if the list offers it. The list holds the sites this Google account
  has verified in Search Console, and the store then shows the site under the name. Else leave it
  empty: it can be added later without a new package
- **Homepage URL:** \`${ADDRESSES.website}\`
- **Support URL:** \`${ADDRESSES.support}\`
- **Mature content:** off

### Other languages

${languages}

## Privacy

${privacyAnswers}

## Distribution

- **Payments:** free of charge, no in-app purchases
- **Visibility:** Public
- **Regions:** all

## Test instructions

No user name and no password. In the additional instructions, paste:

${block(texts.reviewerNotes)}

## Submit

**Submit for review**. Public address after the review:
\`https://chromewebstore.google.com/detail/<item id>\`.
`, 'chrome', 'FIELDS.md');
}

function edge() {
  copyFileSync(join(build, archive('edge')), file('edge', archive('edge')));
  images('edge', [['logo-300.png', 'assets/logo-300.png'], ...pictures]);
  const languages = descriptions('edge');
  write(`# Microsoft Edge Add-ons · ${texts.name} ${own.version}

Dashboard: <https://partner.microsoft.com/dashboard/microsoftedge/overview>. The fields follow
the form's pages.

## Packages

Upload \`${archive('edge')}\`. It is not the Chrome file.

## Availability

- **Visibility:** Public
- **Markets:** all

## Properties

- **Category:** Productivity
- **Website:** \`${ADDRESSES.website}\`
- **Support contact detail:** \`${ADDRESSES.support}\`
- **Mature content:** unticked

## Privacy

${privacyAnswers}

## Store listings, English

- **Description:** \`descriptions/en.txt\`. Do not use **Generate with AI**.
- **Extension logo:** \`images/logo-300.png\` (300 × 300), then **Duplicate this logo for all
  languages**
- **Small promotional tile:** \`images/${SMALL_TILE}\` (440 × 280), then duplicate it
- **Large promotional tile:** \`images/${LARGE_TILE}\` (1400 × 560), then duplicate it
- **Screenshots** (1280 × 800, in this order), then duplicate them, and replace the pictures of the
  languages that have their own:

${screenshotList}

- **YouTube video:** empty
- **Search terms**, those of each language in \`languages.csv\`; in English: ${EDGE_SEARCH_TERMS.en.map((term) => `\`${term}\``).join(', ')}

### Other languages

${languages}
The form asks for a description and a logo in every language of the package before **Publish**
turns active.

## Submit

**Publish**. In **Notes for certification**, paste:

${block(texts.reviewerNotes)}

Public address after certification:
\`https://microsoftedge.microsoft.com/addons/detail/<extension id>\`.
`, 'edge', 'FIELDS.md');
}

function firefox() {
  for (const name of [archive('firefox'), archive('source'), 'amo-metadata.json']) {
    copyFileSync(join(build, name), file('firefox', name));
  }
  images('firefox', [['icon-128.png', 'assets/icon-128.png'],
    ...pictures.slice(0, SCREENSHOTS.length)]);
  const metadata = JSON.parse(readFileSync(join(build, 'amo-metadata.json'), 'utf8'));
  const listings = firefoxListings(texts);
  const captions = JSON.parse(readFileSync(join(HERE, 'listing', 'firefox-captions.json'), 'utf8'));
  for (const [language, entry] of Object.entries(listings)) {
    write(`# ${language}

## Name

${block(entry.name)}

## Summary

${block(entry.summary)}

## Description

${block(entry.description)}

## Developer comments

${block(entry.developer_comments)}

## Privacy policy

${block(entry.privacy_policy)}

## Release notes

${block(entry.release_notes)}

## Captions of the four screenshots, in their order

${block(captions[language].join('\n'))}
`, 'firefox', 'texts', `${language}.md`);
  }
  write(`# Firefox Add-ons · ${texts.name} ${own.version}

An update of the public add-on <https://addons.mozilla.org/firefox/addon/qr-code-barcode-scanner/>.

## From the command line

With the publisher's API key and secret in the shell, from a clean checkout after
\`npm ci --ignore-scripts && npm run build\`:

\`\`\`sh
node_modules/.bin/web-ext sign --source-dir build/firefox --channel listed \\
  --amo-metadata build/amo-metadata.json \\
  --upload-source-code build/${archive('source')} \\
  --api-key "$AMO_JWT_ISSUER" --api-secret "$AMO_JWT_SECRET"
\`\`\`

One command sends the add-on, the source package, the reviewer notes and the texts in
${Object.keys(listings).length} languages.

## Or in the Developer Hub

Open <https://addons.mozilla.org/developers/addon/qr-code-barcode-scanner/versions/submit/>.

- **Upload:** \`${archive('firefox')}\`
- **Platform:** Firefox, not Firefox for Android
- **Do you need to submit source code?** Yes: \`${archive('source')}\`
- **Release notes:** the last block of \`texts/<language>.md\`, for each language
- **Notes to reviewer:**

${block(firefoxReviewerNotes(texts))}

Then, on the listing's edit page:

- **Name and summary:** leave as they are until 7 March 2027. A change of either keeps the page out
  of the search engines for 7 more days
- **Description, developer comments, privacy policy:** \`texts/<language>.md\`
- **Categories:** Photos, Music & Videos; Privacy & Security
- **Tags:** ${metadata.tags.join(', ')}
- **Support email:** \`${SUPPORT_EMAIL}\`
- **Homepage and support site:** leave as they are, they are already set for each language
- **License:** custom, with this name and text:

${block(metadata.version.custom_license.name['en-US'])}

${block(metadata.version.custom_license.text['en-US'].trimEnd())}

- **Icon:** \`images/icon-128.png\` if the page does not show the palm logo
- **Screenshots** (1280 × 800): replace the four public pictures with these, in this order. The
  description names the parcel label of the first one. The caption of each picture is at the end of
  \`texts/<language>.md\`:

${screenshotList}
`, 'firefox', 'FIELDS.md');
}

function walk(directory) {
  return readdirSync(directory).sort().flatMap((entry) => {
    const path = join(directory, entry);
    return statSync(path).isDirectory() ? walk(path) : [path];
  });
}

rmSync(out, { recursive: true, force: true });
chrome();
edge();
firefox();
const files = walk(out);
writeFileSync(join(out, 'SHA256SUMS'), files.map((path) => `${
  createHash('sha256').update(readFileSync(path)).digest('hex')}  ${
  relative(out, path).split('\\').join('/')}\n`).join(''));
for (const store of ['chrome', 'edge', 'firefox']) {
  console.log(`${store}: ${files.filter((path) => relative(out, path).startsWith(store)).length} files`);
}
console.log(`wrote ${out}`);
