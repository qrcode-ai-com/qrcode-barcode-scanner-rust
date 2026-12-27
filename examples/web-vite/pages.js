// The page in each of its languages.
//
//   index.html       the page, once. {{intro.title}} stands where that text goes, and {{> samples}}
//                    where one of the blocks below goes.
//   texts/fr.json    the texts of one language, its links to QR Code AI and its folder. `script`
//                    holds what src/page.js says while it runs.
//   addresses.json   the other links, the same in every language.
//   front-pages.json the front page of the repository in each language, its parts and the guide in that
//                    language, written by ../build-demos.py. A page leads there in place of the English
//                    page of the same name in addresses.json.
//   pictures.json    the pictures of each language, as {{photos.parcel.small}}, written by
//                    ../build-demos.py. A picture that a language does not have is the English one.
//
// English is served at the address of the site, every other language in a folder of its own: fr/,
// de/. Each page is whole in its HTML, before any script runs. In a text, [label](key) is a link of
// `links`, front-pages.json or addresses.json, `text` is code and {name} is filled in by the page.
//
// The build stops when a language lacks a text of texts/en.json or holds one that the page does not
// use, when a text and its translation do not hold the same {names}, when a number lacks one of the
// plural forms of its language, and when a link to QR Code AI leads to another language. To add a
// language, add its file and its name to FOLDED.
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

// In the order of the menu, which is that of the first lines of README.md: the twelve languages it
// shows, then those it folds under "More languages", by name. English is the model.
const SHOWN = ['en', 'fr', 'de', 'es', 'pt-BR', 'it', 'id', 'ja', 'ko', 'zh-CN', 'ru', 'ar'];
const FOLDED = ['af', 'ms', 'ca', 'cs', 'da', 'is', 'lt', 'hu', 'nl', 'nb', 'pl', 'ro', 'sk', 'sl', 'sr', 'fi', 'sv', 'vi', 'tr', 'el', 'bg', 'uk', 'he', 'hi', 'ta', 'th', 'zh-TW'];
const LANGUAGES = [...SHOWN, ...FOLDED];
const SITE = 'https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/';
// The pages of QR Code AI that a page in any language links.
const NINE = ['home', 'qr_scanner', 'bc_scanner', 'qr_app', 'bc_app', 'qr_create', 'bc_create', 'qr_guides', 'bc_guides'];
const DATA = ['addresses.json', 'front-pages.json', 'pictures.json'];
const PLURAL = new Set(['zero', 'one', 'two', 'few', 'many', 'other']);
// The languages written from right to left. The style sheet mirrors their page.
const RIGHT_TO_LEFT = new Set(['ar', 'fa', 'he', 'ur']);

const isObject = (value) => value !== null && typeof value === 'object';
const isPlural = (value) => isObject(value) && !Array.isArray(value) && 'other' in value
  && Object.keys(value).every((key) => PLURAL.has(key));
const escaped = (text) => text.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;').replaceAll('"', '&quot;');
// A heading or a question breaks between words: never after the hyphen of QR-Code, nor inside 二维码.
const KEPT_WHOLE = /(<[^>]*>)|QR-\p{L}+|QR Code|二维码|条形码|條碼/gu;
const keptWhole = (page) => page.replace(/<(h1|h2|summary)\b[^>]*>.*?<\/\1>/gsu,
  (heading) => heading.replace(KEPT_WHOLE, (found, tag) => tag ?? `<span class="whole">${found}</span>`));
const plain = (text) => text.replace(/\[([^\]]+)\]\([^)]+\)/g, '$1').replaceAll('`', '');
const names = (text) => [...new Set(text.match(/\{\w+\}/g) ?? [])].sort().join(' ');

// Every text of a language file by its path, such as intro.title or questions.list.0.answer.
function leaves(value, path = '', found = new Map()) {
  if (isObject(value)) for (const [key, part] of Object.entries(value)) leaves(part, path === '' ? key : `${path}.${key}`, found);
  else found.set(path, value);
  return found;
}

// The plural forms that a language uses for the numbers of the page, each with how many of these
// numbers take it. `many` is for millions in French, Spanish, Italian and Portuguese, which leave it
// out, and for 5 codes in Polish and Russian. `other` is always there: the page falls back on it.
function pluralForms(tag) {
  const rules = new Intl.PluralRules(tag);
  const forms = new Map([['other', 0]]);
  for (let count = 0; count < 1000; count += 1) forms.set(rules.select(count), (forms.get(rules.select(count)) ?? 0) + 1);
  return forms;
}

// What is wrong with the texts of one language, next to the English ones. The cards of links are
// its own: the site does not have the same pages in every language.
function problemsOf(texts, english) {
  const problems = [];
  const { tag, site } = texts.language;
  const compare = (one, other, path) => {
    if (path === 'more.cards' || path === 'links') return;
    if (isPlural(other)) {
      const forms = pluralForms(tag);
      if (!isPlural(one) || Object.keys(one).sort().join() !== [...forms.keys()].sort().join()) { problems.push(`${path} must hold the plural forms ${[...forms.keys()].join(', ')}`); return; }
      for (const [form, count] of forms) {
        // A form for one number alone can say it in words, as Arabic does for one and two.
        if (names(one[form]) !== names(other.other) && !(count === 1 && names(one[form]) === '')) problems.push(`${path}.${form} must hold ${names(other.other)}`);
      }
      return;
    }
    if (isObject(other)) {
      if (!isObject(one)) { problems.push(`${path} is missing`); return; }
      const at = (key) => (path === '' ? key : `${path}.${key}`);
      for (const key of Object.keys(other)) if (key in one) compare(one[key], other[key], at(key)); else problems.push(`${at(key)} is missing`);
      for (const key of Object.keys(one)) if (!(key in other)) problems.push(`${at(key)} is no text of the page`);
      return;
    }
    if (typeof one !== 'string' || (one === '' && other !== '')) problems.push(`${path} is empty`);
    else if (names(one) !== names(other)) problems.push(`${path} must hold ${names(other) || 'no {name}'}`);
  };
  compare(texts, english, '');
  for (const key of NINE) if (!(key in texts.links)) problems.push(`links.${key} is missing`);
  for (const [key, address] of Object.entries(texts.links)) {
    if (!`${address}/`.startsWith(`https://qrcode-ai.com/${site}/`)) problems.push(`links.${key} leads to another language than ${site}`);
  }
  return problems;
}

// The texts that the scripts of the page name, each as words.a.b, or as words.a[...] for the whole
// of words.a, next to those that a language file holds.
function problemsOfScripts(root, script) {
  const code = ['main.js', 'page.js', 'outlines.js'].map((name) => readFileSync(join(root, 'src', name), 'utf8')).join('\n');
  const said = new Set([...code.matchAll(/\bwords((?:\??\.\w+)+)(\[)?/g)].map(([, path, bracket]) => path.slice(1) + (bracket ? '.' : '')));
  const problems = [];
  const paths = [...leaves(script).keys()];
  for (const path of paths) {
    const parts = path.split('.');
    const above = parts.slice(0, -1).join('.');
    if (!said.has(path) && !said.has(`${above}.`) && !(said.has(above) && PLURAL.has(parts.at(-1)))) problems.push(`script.${path} is used by no script`);
  }
  for (const path of said) {
    const whole = path.replace(/\.$/, '');
    if (!paths.some((one) => one === whole || one.startsWith(`${whole}.`))) problems.push(`script.${whole} is missing, and a script says it`);
  }
  return problems;
}

function readAll(root) {
  const listed = readdirSync(join(root, 'texts')).map((name) => name.replace(/\.json$/, '')).sort();
  if (listed.join() !== [...LANGUAGES].sort().join()) throw new Error(`texts/ holds ${listed.join(', ')}, and SHOWN and FOLDED in pages.js name ${LANGUAGES.join(', ')}`);
  const all = LANGUAGES.map((name) => JSON.parse(readFileSync(join(root, 'texts', `${name}.json`), 'utf8')));
  const problems = all.flatMap((texts, index) => {
    const wrong = problemsOf(texts, all[0]);
    if (texts.language.tag !== LANGUAGES[index]) wrong.push(`language.tag must be ${LANGUAGES[index]}`);
    return wrong.map((problem) => `texts/${LANGUAGES[index]}.json: ${problem}`);
  });
  problems.push(...problemsOfScripts(root, all[0].script).map((problem) => `texts/en.json: ${problem}`));
  if (problems.length > 0) throw new Error(`The texts of the page do not match:\n  ${problems.join('\n  ')}`);
  return all;
}

// The page in one language. relative: the build does not know its address, so a link names the file
// of the other page and not its folder, which some hosts do not open.
function pageIn(template, texts, all, { addresses, frontPages, pictures }, relative) {
  const { language, links } = texts;
  // The pages of the repository and of the guide that exist in this language.
  const own = frontPages[language.tag] ?? {};
  const shown = { ...texts, photos: { ...pictures.en, ...pictures[language.tag] } };
  const root = language.folder === '' ? '' : '../';
  const used = new Set();
  const addressOf = ({ folder }) => `${SITE}${folder === '' ? '' : `${folder}/`}`;
  const cardOf = ({ folder }) => `${SITE}social-card${folder === '' ? '' : `-${folder}`}.jpg`;
  const text = (path) => {
    const value = path.split('.').reduce((part, key) => part?.[key], shown);
    if (value === undefined || isObject(value)) throw new Error(`${path.startsWith('photos.') ? 'pictures.json' : `texts/${language.tag}.json`} holds no ${path}, and the page shows it`);
    used.add(path);
    return String(value);
  };
  const link = (key, label) => {
    if (key.startsWith('#')) return `<a href="${key}">${label}</a>`;
    if (key in links) { used.add(`links.${key}`); return `<a href="${links[key]}" rel="noopener" target="_blank">${label}</a>`; }
    if (key in own) return `<a href="${own[key]}" rel="noopener" target="_blank" hreflang="${language.tag}">${label}</a>`;
    if (!(key in addresses)) throw new Error(`texts/${language.tag}.json links ${key}, which is no key of its links, of front-pages.json or of addresses.json`);
    const spoken = language.tag === 'en' ? '' : ' hreflang="en"';
    if (!addresses[key].startsWith('https://')) return `<a href="${root}${addresses[key]}"${spoken}>${label}</a>`;
    return `<a href="${addresses[key]}" rel="noopener" target="_blank"${spoken}>${label}</a>`;
  };
  const marked = (value) => escaped(value).replace(/`([^`]+)`/g, '<code>$1</code>').replace(/\[([^\]]+)\]\(([^)]+)\)/g, (_, label, key) => link(key, label));
  const html = (path) => marked(text(path));
  const pageLink = ({ language: other }) => {
    const folder = `${root}${other.folder === '' ? '' : `${other.folder}/`}`;
    return `<a href="${relative ? `${folder}index.html` : folder || './'}" lang="${other.tag}" hreflang="${other.tag}"${other.tag === language.tag ? ' aria-current="page"' : ''}>${escaped(other.name)}</a>`;
  };
  // The languages to choose from. The one of the page is always in sight: first, when it is one of
  // those that the others fold.
  const pageLinks = () => {
    const [shown, folded] = [true, false].map((sight) => all.filter(({ language: { tag } }) => (SHOWN.includes(tag) || tag === language.tag) === sight).map(pageLink));
    if (!SHOWN.includes(language.tag)) shown.unshift(shown.pop());
    return `${shown.join('\n    ')}
    <details class="more-languages">
      <summary>${html('language.more')}</summary>
      <div>
        ${folded.join('\n        ')}
      </div>
    </details>`;
  };

  const blocks = {
    alternates: () => [...all.map((one) => [one.language.tag, addressOf(one.language)]), ['x-default', SITE]]
      .map(([tag, address]) => `<link rel="alternate" hreflang="${tag}" href="${address}">`).join('\n'),
    data: () => {
      const list = (path, size) => Array.from({ length: size }, (_, index) => plain(text(`${path}.${index}`)));
      return JSON.stringify({ '@context': 'https://schema.org', '@graph': [
        { '@type': 'WebApplication', '@id': `${addressOf(language)}#app`, name: 'QR Code & Barcode Scanner', url: addressOf(language),
          description: text('meta.app'), image: cardOf(language), applicationCategory: 'UtilitiesApplication', operatingSystem: 'Any',
          browserRequirements: 'Requires JavaScript and WebAssembly', inLanguage: language.tag, isAccessibleForFree: true,
          offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' }, featureList: list('meta.features', texts.meta.features.length),
          sameAs: [addresses.repository, addresses.npm_wasm], publisher: { '@type': 'Organization', name: 'QR Code AI', url: links.home } },
        { '@type': 'FAQPage', '@id': `${addressOf(language)}#questions`, inLanguage: language.tag,
          mainEntity: texts.questions.list.map((_, index) => ({ '@type': 'Question', name: plain(text(`questions.list.${index}.question`)),
            acceptedAnswer: { '@type': 'Answer', text: plain(text(`questions.list.${index}.answer`)) } })) },
      ] }, null, 1).replaceAll('<', '\\u003c');
    },
    languages: () => `<button type="button" class="language-button" popovertarget="languages"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3.5a8.5 8.5 0 1 0 0 17 8.5 8.5 0 0 0 0-17M3.5 12h17M12 3.5c2.4 2.3 3.6 5.1 3.6 8.5s-1.2 6.2-3.6 8.5c-2.4-2.3-3.6-5.1-3.6-8.5s1.2-6.2 3.6-8.5"/></svg><span class="offstage">${html('language.label')} </span><span>${html('language.name')}</span></button>
  <nav id="languages" popover aria-label="${html('language.label')}">
    ${pageLinks()}
  </nav>`,
    'language-list': pageLinks,
    cards: () => {
      const tints = ['camera', 'maker', 'builder'];
      return `<div class="links${texts.more.cards.length === 3 ? ' three' : ''}">\n${texts.more.cards.map((card, index) => `      <div class="${tints[index]}">
        <h3>${html(`more.cards.${index}.title`)}</h3>
        <ul>
${card.rows.map((_, row) => `          <li>${html(`more.cards.${index}.rows.${row}`)}</li>`).join('\n')}
        </ul>
      </div>`).join('\n')}\n    </div>`;
    },
    questions: () => texts.questions.list.map((_, index) => `      <details${index === 0 ? ' open' : ''}>
        <summary>${html(`questions.list.${index}.question`)}</summary>
        <p>${html(`questions.list.${index}.answer`)}</p>
      </details>`).join('\n'),
    // The assistants, each with its badge. The words of the badges are English: another language has
    // the name of each assistant alone.
    assistants: () => {
      const question = encodeURIComponent(prompt()).replace(/[!'()*]/g, (letter) => `%${letter.charCodeAt(0).toString(16).toUpperCase()}`);
      // Some servers refuse a longer address, and a letter of Tamil or Thai takes nine characters in one.
      if (question.length > 7950) throw new Error(`texts/${language.tag}.json: ask.prompt takes ${question.length} characters in an address, and an assistant opens with at most 7950`);
      const row = ([name, badge, width, address, asks]) => {
        const href = `href="${address}${asks ? question : ''}"`;
        return language.tag === 'en'
          ? `      <a ${href}><img src="/actions/${badge}-v2.svg" alt="Ask ${name}" width="${width}" height="36" loading="lazy"></a>`
          : `      <a class="chip" ${href}>${name}</a>`;
      };
      return ASSISTANTS.map(row).join('\n');
    },
    prompt: () => escaped(prompt()).replaceAll('&quot;', '"'),
    texts: () => JSON.stringify(texts.script).replaceAll('<', '\\u003c'),
  };
  // The question that an assistant opens with: the text, then the public pages it should read.
  const prompt = () => {
    const pages = ['qr_guides', 'bc_guides', 'qr_scanner', 'bc_scanner', 'qr_create', 'bc_create'].map((key) => links[key]);
    return `${text('ask.prompt')} ${[addressOf(language), addresses.page_source, ...pages].join(' ')}`;
  };

  // A guide in English is announced as such, in brackets, and one in the language is not.
  if (language.tag !== 'en' && (own.guide === undefined) !== /[(（]/.test(text('script.next.guideEnd'))) {
    throw new Error(`texts/${language.tag}.json: next.guideEnd does not say the language of the guide that front-pages.json gives`);
  }

  // The player of the film, in the language of the page, with its subtitles when that is not English.
  // YouTube still writes the old codes of Hebrew and of Norwegian.
  const film = new URLSearchParams({ hl: language.tag });
  if (language.tag !== 'en') {
    film.set('cc_lang_pref', { he: 'iw', nb: 'no' }[language.tag] ?? language.tag);
    film.set('cc_load_policy', '1');
  }
  film.set('autoplay', '1');

  const computed = { 'page.address': addressOf(language), 'page.card': cardOf(language),
    'page.film': escaped(`https://www.youtube-nocookie.com/embed/${new URL(addresses.film).searchParams.get('v')}?${film}`),
    'page.direction': RIGHT_TO_LEFT.has(language.tag.split('-')[0]) ? 'rtl' : 'ltr',
    // Where an image without a code leads: the guide in the language, or the English page about it.
    'page.guide': own.guide ?? addresses.not_scanning, 'page.guideLanguage': own.guide ? language.tag : 'en' };
  const filled = keptWhole(template
    .replace(/\{\{> ([\w-]+)\}\}/g, (_, name) => blocks[name]())
    // {{next.scan name=pictures.parcel.name}} puts another text in place of {name}.
    .replace(/\{\{([\w.-]+)(?: (\w+)=([\w.-]+))?\}\}/g, (_, path, name, other) => computed[path]
      ?? (name ? html(path).replace(`{${name}}`, () => html(other)) : html(path))));
  if (filled.includes('{{')) throw new Error(`index.html holds a place that pages.js does not know: ${filled.slice(filled.indexOf('{{')).slice(0, 60)}`);

  const given = new Set(['language.tag', 'language.folder', 'language.site', 'language.og', 'language.name', 'language.label']);
  const unused = [...leaves(texts).keys()].filter((path) => !used.has(path) && !given.has(path) && !path.startsWith('script.'));
  if (unused.length > 0) throw new Error(`texts/${language.tag}.json holds texts that the page does not show: ${unused.join(', ')}`);
  return filled;
}

// Each assistant: its name, its badge and how wide that is, its address, and whether the address
// takes a question.
const ASSISTANTS = [
  ['ChatGPT', 'chatgpt', 148, 'https://chatgpt.com/?q=', true],
  ['Claude', 'claude', 140, 'https://claude.ai/new?q=', true],
  ['Gemini', 'gemini', 140, 'https://gemini.google.com/', false],
  ['Grok', 'grok', 124, 'https://grok.com/?q=', true],
  ['Perplexity', 'perplexity', 172, 'https://www.perplexity.ai/?q=', true],
  ['Copilot', 'copilot', 148, 'https://copilot.com/', false],
  ['DeepSeek', 'deepseek', 156, 'https://chat.deepseek.com/', false],
  ['Meta AI', 'meta-ai', 148, 'https://www.meta.ai/', false],
  ['Qwen', 'qwen', 124, 'https://qwen.ai/', false],
];

// The Vite plugin: English is index.html, and each other language is a page of the same template
// that Vite is told to find at fr/index.html, where there is no file.
export function languagePages() {
  const root = import.meta.dirname;
  let base = '/';
  const template = () => readFileSync(join(root, 'index.html'), 'utf8');
  const pages = () => {
    const all = readAll(root);
    const [addresses, frontPages, pictures] = DATA.map((name) => JSON.parse(readFileSync(join(root, name), 'utf8')));
    return new Map(all.map((texts) => [texts.language.folder, (html) => pageIn(html, texts, all, { addresses, frontPages, pictures }, base === '' || base === './')]));
  };
  const folders = readAll(root).map(({ language }) => language.folder);
  const files = new Map(folders.filter((folder) => folder !== '').map((folder) => {
    if (existsSync(join(root, folder, 'index.html'))) throw new Error(`${folder}/index.html is written by the build: remove that file`);
    return [join(root, folder, 'index.html'), folder];
  }));
  return {
    name: 'language-pages',
    config: () => ({ build: { rolldownOptions: { input: [join(root, 'index.html'), ...files.keys()] } } }),
    configResolved(config) { base = config.base; },
    resolveId: (id) => (files.has(id) ? id : null),
    load: (id) => (files.has(id) ? template() : null),
    transformIndexHtml: {
      order: 'pre',
      handler(html, { path }) {
        const folder = path.split('/').at(-2) ?? '';
        return pages().get(folders.includes(folder) ? folder : '')(html);
      },
    },
    configureServer(server) {
      server.middlewares.use(async (request, response, next) => {
        const [, folder, rest] = /\/([\w-]+)(\/(?:index\.html)?)?$/.exec((request.url ?? '').split('?')[0]) ?? [];
        if (!folder || !folders.includes(folder)) { next(); return; }
        if (rest === undefined) { response.writeHead(302, { Location: `${folder}/` }); response.end(); return; }
        try {
          const html = await server.transformIndexHtml(`/${folder}/index.html`, template(), request.originalUrl);
          response.setHeader('Content-Type', 'text/html; charset=utf-8');
          response.end(html);
        } catch (error) { next(error); }
      });
    },
    handleHotUpdate({ file, server }) {
      if (file.startsWith(join(root, 'texts')) || DATA.some((name) => file === join(root, name))) server.ws.send({ type: 'full-reload' });
    },
  };
}
