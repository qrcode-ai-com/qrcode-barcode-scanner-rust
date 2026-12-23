// The module's own layout, language file, stylesheet and scripts on a plain page, without Joomla:
// what test/page.mjs opens in a browser on a computer that has no Docker.
//
// The layout is the packaged tmpl/default.php. This file knows the few PHP expressions it uses and
// stops on any other, so that a change of the layout is seen here and never skipped. The real PHP
// runs in test/joomla.mjs, on a real Joomla site.
import { createServer } from 'node:http';
import { readFileSync } from 'node:fs';
import { dirname, extname, join, normalize, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = resolve(dirname(fileURLToPath(import.meta.url)), '..');
export const MODULE = 'mod_qrcodebarcodescanner';
const BUILT = join(HERE, 'build', MODULE);
const KEY = 'MOD_QRCODEBARCODESCANNER_';
const MIME = { '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm',
  '.json': 'application/json', '.html': 'text/html; charset=utf-8' };

const read = (path) => readFileSync(join(BUILT, path), 'utf8');
const escape = (value) => String(value).replaceAll('&', '&amp;').replaceAll('<', '&lt;')
  .replaceAll('>', '&gt;').replaceAll('"', '&quot;').replaceAll("'", '&#039;');

/** The strings a site in the language `tag` shows, by key. */
export function language(tag = 'en-GB') {
  return new Map([...read(`language/${tag}/${MODULE}.ini`).matchAll(/^([A-Z0-9_]+)="(.*)"$/gm)]
    .map((match) => [match[1], match[2]]));
}

/** What the Dispatcher passes to the script module, from its own lists. */
export function scriptTexts(strings = language()) {
  const dispatcher = read('src/Dispatcher/Dispatcher.php');
  const names = (list) => [...new RegExp(`const ${list} = \\[([^\\]]*)\\]`).exec(dispatcher)[1]
    .matchAll(/'([A-Za-z0-9_]+)'/g)].map((match) => match[1]);
  const string = (key) => {
    if (!strings.has(key)) throw new Error(`the language file has no ${key}`);
    return strings.get(key);
  };
  const last = Number(/const COUNTS = (\d+);/.exec(dispatcher)[1]);
  return {
    ...Object.fromEntries(names('TEXTS').map((name) => [name, string(`${KEY}JS_${name.toUpperCase()}`)])),
    // As Joomla's Text::plural does: the text of that number when the language has one, else the general one.
    counts: Array.from({ length: last }, (_, index) => (strings.get(`${KEY}JS_COUNT_${index + 1}`)
      ?? string(`${KEY}JS_COUNT`)).replace('%d', index + 1)),
    kinds: Object.fromEntries(names('KINDS').map((name) => [name, string(`${KEY}KIND_${name.toUpperCase()}`)])),
  };
}

/** The markup of one module. `texts` replaces what the script module says. */
export function markup({ id = 7, profile = 'full', showReport = false, showCredit = false, texts = {}, tag = 'en-GB' } = {}) {
  const strings = language(tag);
  const info = JSON.parse(read('media/vendor/qrcode-barcode-scanner-wasm/build-info.json'));
  const scanner = { profile, texts: { ...scriptTexts(strings), ...texts },
    engine: { package: info.package, version: info.version, wasm_sha256: info.wasm.sha256 } };
  const module = `qrcode-barcode-scanner-${id}`;
  let html = read('tmpl/default.php').replace(/^<\?php[\s\S]*?\?>\n/, '');
  const replace = (pattern, value) => { html = html.replace(pattern, value); };
  replace(/<\?php foreach \(\$profiles as \$value => \$label\) : \?>([\s\S]*?)<\?php endforeach; \?>/,
    (_, option) => ['full', 'fast', 'frame'].map((value) => option
      .replace('<?php echo $e($value); ?>', value)
      .replace("<?php echo $value === $scanner['profile'] ? ' selected' : ''; ?>", value === profile ? ' selected' : '')
      .replace('<?php echo $e($label); ?>', escape(strings.get(`${KEY}PROFILE_${value.toUpperCase()}`)))).join(''));
  replace(/<\?php if \(\$scanner\['showCredit'\]\) : \?>([\s\S]*?)<\?php endif; \?>/,
    (_, credit) => (showCredit ? credit : ''));
  replace(/<\?php echo Text::sprintf\(\s*'([A-Z_]+)',\s*'([^']*)' \. \$e\(Text::_\('([A-Z_]+)'\)\) \. '([^']*)'\s*\); \?>/,
    (_, key, before, url, after) => strings.get(key).replace('%s', before + escape(strings.get(url)) + after));
  replace("<?php echo $scanner['showReport'] ? '' : ' hidden'; ?>", showReport ? '' : ' hidden');
  replace(/<\?php echo \$e\(json_encode\(\$scanner\['texts'\][^)]*\)\); \?>/, () => escape(JSON.stringify(scanner.texts)));
  replace(/<\?php echo \$e\(Text::_\('([A-Z_]+)'\)\); \?>/g, (whole, key) => (strings.has(key) ? escape(strings.get(key)) : whole));
  replace(/<\?php echo \$e\(\$id \. '([a-z-]+)'\); \?>/g, (_, suffix) => module + suffix);
  replace(/<\?php echo \$e\(\$scanner\['(\w+)'\]\['(\w+)'\]\); \?>/g, (_, group, name) => escape(scanner[group][name]));
  const left = /<\?php[\s\S]*?\?>/.exec(html);
  if (left) throw new Error(`the layout has an expression this test does not know: ${left[0]}`);
  return html;
}

/** A page around `body`, with the module's stylesheet and script module. */
export function page(body, { head = '', attributes = 'lang="en"' } = {}) {
  return `<!DOCTYPE html>
<html ${attributes}><head><meta charset="utf-8"><title>Scan a code</title>
<meta name="viewport" content="width=device-width, initial-scale=1">
<link rel="icon" href="data:,">${head}
<link rel="stylesheet" href="/media/${MODULE}/css/scanner.css">
<script type="module" src="/media/${MODULE}/js/view.js"></script></head>
<body>${body}</body></html>`;
}

/** Serves `pages` (a Map of path to HTML), the module's media and the files of `folders`. */
export async function serve(pages, folders = {}) {
  const roots = { [`/media/${MODULE}/`]: join(BUILT, 'media'), ...folders };
  const server = createServer((request, response) => {
    const path = normalize(decodeURIComponent(new URL(request.url, 'http://localhost').pathname));
    const send = (status, type, body) => {
      response.writeHead(status, { 'content-type': type, 'cache-control': 'no-store' });
      response.end(body);
    };
    if (pages.has(path)) {
      const answer = pages.get(path);
      const { html, headers = {} } = typeof answer === 'string' ? { html: answer } : answer;
      for (const [name, value] of Object.entries(headers)) response.setHeader(name, value);
      send(200, MIME['.html'], html);
      return;
    }
    const root = Object.keys(roots).find((prefix) => path.startsWith(prefix));
    try {
      if (!root) throw new Error('no such page');
      send(200, MIME[extname(path)] ?? 'application/octet-stream', readFileSync(join(roots[root], path.slice(root.length))));
    } catch {
      send(404, 'text/plain', 'not found');
    }
  });
  await new Promise((done) => { server.listen(0, '127.0.0.1', done); });
  return { origin: `http://127.0.0.1:${server.address().port}`, close: () => new Promise((done) => { server.close(done); server.closeAllConnections(); }) };
}
