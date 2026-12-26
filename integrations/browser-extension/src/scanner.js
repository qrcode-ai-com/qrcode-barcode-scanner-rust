// The scanner page, shown as the toolbar popup and as a tab. It reads an image the user drops,
// pastes or chooses, or the one sent by the "Scan this image" menu item, shows that image with
// each code outlined on it, and lists each code as text. It follows the page contract of
// distribution/acceptance/README.md: #file, #profile, #result (data-state, data-scan) and
// #report-json (data-scan, data-profile). #profile is a group of three radio buttons here.
import { asShown, jpegOrientation, outline, shapes } from './picture.js';
import {
  chooseProfile, describeDetections, finalState, fromBase64,
} from './results.js';
import { initialize, kindLabel, messages } from './i18n.js';
import { uiLanguage } from './region.js';

// Absent when the page is opened outside the extension, as the Firefox page test does.
const api = globalThis.browser ?? globalThis.chrome;
const extension = Boolean(api && api.runtime && api.runtime.id);
const firefox = Boolean(globalThis.browser && globalThis.browser.runtime
  && typeof globalThis.browser.runtime.getBrowserInfo === 'function');

const params = new URLSearchParams(location.search);
const view = params.get('view') === 'popup' ? 'popup' : 'tab';
document.documentElement.dataset.view = view;
const t = await messages(api);
initialize(t, uiLanguage(api));
// A file name or a host keeps its own direction inside a right-to-left sentence.
const isolate = (value) => `\u2068${value}\u2069`;

const $ = (id) => document.getElementById(id);
const fileInput = $('file');
const profileGroup = $('profile');
const result = $('result');
const summaryText = $('summary');
const list = $('detections');
const reportJson = $('report-json');
const drop = $('drop');
const another = $('another');
const frame = $('frame');
const preview = $('preview');
const outlines = $('outlines');

const PROFILE_KEY = 'qrscan.profile';
profileGroup.querySelector(`[value="${chooseProfile(readStored(PROFILE_KEY))}"]`).checked = true;
const chosenProfile = () => profileGroup.querySelector(':checked').value;

let current = null; // { bytes: Uint8Array, name, address, shown: Promise of the picture's size }
let scans = 0;
let ready = false;

function readStored(key) {
  try { return localStorage.getItem(key); } catch { return null; }
}

function setState(state, text) {
  result.dataset.state = state;
  summaryText.textContent = text;
  $('read').hidden = !text;
}

/** With an image on the page, the drop zone gives its place to one row: the image and its facts. */
function fold(folded) {
  const focused = document.activeElement;
  const moves = focused === another || focused === $('choose');
  document.documentElement.toggleAttribute('data-folded', folded);
  drop.hidden = folded;
  another.hidden = !folded;
  if (moves) (folded ? another : $('choose')).focus();
}

// ------------------------------------------------------------------ the scanner worker

let worker = null;
let nextId = 0;
const replies = new Map();

function startWorker() {
  worker = new Worker(new URL('./scanner-worker.js', import.meta.url), { type: 'module' });
  worker.onmessage = (event) => {
    const resolve = replies.get(event.data && event.data.id);
    if (resolve) { replies.delete(event.data.id); resolve(event.data); }
  };
  // A worker that cannot start (a blocked module, a refused policy) answers nothing.
  worker.onerror = (event) => {
    event.preventDefault();
    const error = { name: 'Error', message: event.message || 'The scanner worker could not start' };
    for (const [id, resolve] of replies) {
      replies.delete(id);
      resolve({ id, ok: false, phase: 'load', error });
    }
  };
}

function ask(request, transfer = []) {
  return new Promise((resolve) => {
    nextId += 1;
    replies.set(nextId, resolve);
    worker.postMessage({ ...request, id: nextId }, transfer);
  });
}

function failure(reply) {
  const code = reply.error?.qrs || reply.error?.code;
  const message = t(reply.phase === 'load' ? 'loadError' : 'readError');
  return code ? `${message} (${code})` : message;
}

// ------------------------------------------------------------------ showing a report

function clearResults() {
  list.replaceChildren();
  outlines.replaceChildren();
}

/** Forget the image and everything read from it, a scan still running included. */
function clearImage() {
  scans += 1;
  current = null;
  clearResults();
  reportJson.textContent = '';
  $('report-facts').textContent = '';
  void showPicture(null);
  fold(false);
}

/** The address of the picture being decoded, or nothing. */
let held = '';

function release() {
  if (held) URL.revokeObjectURL(held);
  held = '';
}

/**
 * Show the image that is being read, from the bytes this page already holds: no request is made.
 * Its address lives until the browser has decoded it, or until the next image takes its place:
 * Chromium never answers a decode() whose picture was removed meanwhile.
 * Resolves to its size, or to null when the browser cannot show it.
 */
async function showPicture(image) {
  release();
  frame.hidden = true;
  outlines.replaceChildren();
  preview.removeAttribute('src');
  $('image-name').hidden = !image;
  if (!image) return null;
  $('image-name').textContent = image.name;
  $('image-name').title = image.address;
  const address = URL.createObjectURL(new Blob([image.bytes]));
  held = address;
  try {
    preview.src = address;
    await preview.decode();
  } catch {
    return null;
  } finally {
    if (held === address) release();
  }
  if (image !== current) return null;
  const { naturalWidth: width, naturalHeight: height } = preview;
  outlines.setAttribute('viewBox', `0 0 ${width} ${height}`);
  frame.hidden = false;
  return { width, height };
}

function svg(name, attributes) {
  const element = document.createElementNS('http://www.w3.org/2000/svg', name);
  for (const [key, value] of Object.entries(attributes)) element.setAttribute(key, value);
  return element;
}

/** Outline each code on the picture. A dark edge under a bright line shows on any colour. */
function drawOutlines(report, { width, height }) {
  const orientation = jpegOrientation(current.bytes);
  outlines.replaceChildren(...shapes(report).map(({ index, points }) => {
    const d = outline(points.map((point) => asShown(point, orientation, width, height)));
    const shape = svg('g', { 'data-index': index });
    shape.append(svg('path', { d, class: 'edge' }), svg('path', { d, class: 'line' }));
    return shape;
  }));
}

/** Point at a code on the picture while its card is under the pointer or holds the focus. */
function pointAt(index, card) {
  const on = card.matches(':hover') || card.contains(document.activeElement);
  for (const shape of outlines.querySelectorAll(`[data-index="${index}"]`)) {
    shape.classList.toggle('on', on);
  }
}

function note(text, className = 'note') {
  const paragraph = document.createElement('p');
  paragraph.className = className;
  paragraph.textContent = text;
  return paragraph;
}

function copyButton(label, value) {
  const button = document.createElement('button');
  button.type = 'button';
  button.className = 'copy';
  button.textContent = label;
  let timer = 0;
  button.addEventListener('click', async () => {
    // The button keeps its width, so that nothing beside it moves.
    button.style.minWidth = `${button.offsetWidth}px`;
    let copied = true;
    try { await navigator.clipboard.writeText(value); } catch { copied = false; }
    button.textContent = t(copied ? 'copied' : 'copyError');
    button.classList.toggle('done', copied);
    clearTimeout(timer);
    timer = setTimeout(() => {
      button.textContent = label;
      button.classList.remove('done');
    }, 1600);
  });
  return button;
}

function renderDetections(report) {
  clearResults();
  const rows = describeDetections(report);
  result.classList.toggle('many', rows.length > 2);
  for (const row of rows) {
    const item = document.createElement('li');
    item.className = 'detection';
    item.dataset.symbology = row.symbology;

    const meta = document.createElement('p');
    meta.className = 'meta';
    const format = document.createElement('bdi');
    format.className = 'format';
    format.textContent = row.format;
    meta.append(format, ` \u00B7 ${kindLabel(row.kind, t)}`);
    if (row.occurrences > 1) meta.append(` \u00B7 \u00D7 ${row.occurrences}`);

    // Decoded text is shown as text only: textContent, never markup.
    // The list is the live region: an <output> here would be read out a second time.
    const text = document.createElement('p');
    text.className = 'text';
    text.dir = row.url ? 'ltr' : 'auto';
    if (row.site) {
      const site = document.createElement('b');
      site.textContent = row.site[1];
      text.append(row.site[0], site, row.site[2]);
    } else {
      text.textContent = row.shown;
    }
    text.dataset.exact = row.hidden === 0 ? 'true' : 'false';

    item.append(meta, text);
    if (row.hidden > 0) item.append(note(`${t('hiddenChars')} (${row.hidden})`));
    if (row.lossy) item.append(note(t('lossy')));
    if (row.host) {
      const site = document.createElement('bdi');
      site.dir = 'ltr';
      site.textContent = row.host;
      const line = note(`${t('openLink')}: `, 'site');
      line.append(site);
      item.append(line);
    }
    if (row.url) item.append(note(t('checkLink'), 'hint'));

    const actions = document.createElement('div');
    actions.className = 'actions';
    actions.append(copyButton(t('copy'), row.text));
    if (row.lossy) actions.append(copyButton(`${t('raw')} (base64)`, row.raw));
    if (row.url) {
      const open = document.createElement('a');
      open.className = 'open';
      open.href = row.url;
      open.target = '_blank';
      open.rel = 'noopener noreferrer';
      open.textContent = t('openLink');
      actions.append(open);
    }
    item.append(actions);
    for (const name of ['pointerenter', 'pointerleave', 'focusin', 'focusout']) {
      item.addEventListener(name, () => pointAt(row.index, item));
    }
    list.append(item);
  }
}

async function scanCurrent() {
  if (!current || !ready) return;
  const image = current;
  const profile = chosenProfile();
  scans += 1;
  const scan = scans;
  result.dataset.scan = String(scan);
  // The previous result goes first: a failed or empty scan never leaves an older code on screen.
  clearResults();
  // After an error the image left the page: another mode brings it back.
  if (!drop.hidden) {
    image.shown = showPicture(image);
    fold(true);
  }
  $('report-facts').textContent = '';
  setState('scanning', t('scanning'));
  const bytes = current.bytes.slice().buffer;
  const reply = await ask({ type: 'scan', bytes, profile }, [bytes]);
  if (scan !== scans) return;
  reportJson.dataset.scan = String(scan);
  reportJson.dataset.profile = profile;
  if (!reply.ok) {
    reportJson.textContent = '';
    void showPicture(null);
    fold(false);
    setState('error', failure(reply));
    return;
  }
  reportJson.textContent = JSON.stringify(reply.report, null, 2);
  renderDetections(reply.report);
  const state = finalState(reply.report);
  const facts = [t(profile)];
  if (Number.isFinite(reply.ms)) facts.push(`${Math.round(reply.ms)} ms`);
  $('report-facts').textContent = facts.join(' \u00B7 ');
  setState(state, t(state === 'result' ? 'found' : state));
  if (state === 'result') {
    const count = document.createElement('span');
    count.className = 'count';
    count.textContent = String(reply.report.detections.length);
    summaryText.append(' ', count);
  }
  const size = await image.shown;
  if (size && scan === scans) drawOutlines(reply.report, size);
}

function useImage(bytes, name, address = '') {
  current = { bytes, name, address };
  current.shown = showPicture(current);
  fold(true);
  return scanCurrent();
}

async function useFile(file) {
  if (!file) return;
  let bytes;
  try {
    bytes = new Uint8Array(await file.arrayBuffer());
  } catch {
    clearImage();
    setState('error', t('readError'));
    return;
  }
  $('source').hidden = true;
  await useImage(bytes, file.name || t('image'));
}

// ------------------------------------------------------------------ the image from the menu

const REASONS = {
  permission: () => t('permission'),
  unsupported: () => t('readError'),
  http: (answer) => `HTTP ${answer.status} \u00B7 ${t('readError')}`,
  'too-large': () => t('large'),
  unreadable: () => t('readError'),
  expired: () => t('expired'),
};

function showSource(answer) {
  // An image that was read is on the page with its site: this box is for one that was not.
  $('source').hidden = answer.ok;
  const address = String(answer.srcUrl || '');
  $('source-title').textContent = answer.host
    ? `${t('image')} \u00B7 ${isolate(answer.host)}` : t('image');
  $('source-url').textContent = address.length > 240 ? `${address.slice(0, 240)}...` : address;
  $('source-url').title = address.slice(0, 2048);
  const reason = REASONS[answer.reason] || REASONS.unreadable;
  $('source-message').textContent = answer.ok ? '' : reason(answer);
  const allow = $('allow-site');
  allow.hidden = answer.reason !== 'permission';
  if (!allow.hidden) {
    allow.textContent = `${t('allow')} \u00B7 ${isolate(answer.host)}`;
    allow.onclick = () => { void allowAndRead(answer); };
  }
}

// A per-site permission, asked for on the user's click only. With it, the background reads
// the image again; the page never fetches an image itself.
async function allowAndRead(answer) {
  let granted = false;
  try {
    granted = await api.permissions.request({ origins: [answer.pattern] });
  } catch {
    granted = false;
  }
  if (!granted) {
    $('source-message').textContent = `${t('denied')} ${isolate(answer.host)} ${t('readError')}`;
    return;
  }
  let again;
  try {
    again = await api.runtime.sendMessage({ type: 'qrscan:read-again', srcUrl: answer.srcUrl });
  } catch {
    again = undefined;
  }
  const fallback = { ...answer, reason: 'unreadable' };
  await showAnswer(again && typeof again === 'object' ? again : fallback);
}

async function showAnswer(answer) {
  showSource(answer);
  if (answer.ok) {
    const name = answer.host ? isolate(answer.host) : t('image');
    await useImage(fromBase64(answer.base64), name, String(answer.srcUrl || '').slice(0, 2048));
  } else if (!current) {
    fold(false);
    setState('ready', '');
  }
}

async function takeRequest(id) {
  summaryText.textContent = t('scanning');
  let answer;
  try {
    answer = await api.runtime.sendMessage({ type: 'qrscan:take-request', id });
  } catch {
    answer = undefined;
  }
  const fallback = { ok: false, reason: 'expired' };
  await showAnswer(answer && typeof answer === 'object' ? answer : fallback);
}

// ------------------------------------------------------------------ inputs

profileGroup.addEventListener('change', () => {
  try { localStorage.setItem(PROFILE_KEY, chosenProfile()); } catch { /* private mode */ }
  void scanCurrent();
});

fileInput.addEventListener('change', () => {
  const [file] = fileInput.files;
  void useFile(file);
  // The same file, chosen again, is a new choice.
  fileInput.value = '';
});

function chooseFile() {
  // Firefox closes a popup when its file chooser opens: choose from a tab there.
  if (firefox && view === 'popup') {
    void api.tabs.create({ url: api.runtime.getURL('scanner.html') }).then(() => window.close());
    return;
  }
  fileInput.click();
}
$('choose').addEventListener('click', chooseFile);
another.addEventListener('click', chooseFile);

if (extension && view === 'popup') {
  const openTab = $('open-tab');
  openTab.hidden = false;
  openTab.addEventListener('click', () => {
    void api.tabs.create({ url: api.runtime.getURL('scanner.html') }).then(() => window.close());
  });
}

// An image can be dropped anywhere on the page, before a result and after it.
const over = (on) => document.documentElement.classList.toggle('over', on);
for (const name of ['dragenter', 'dragover']) {
  document.addEventListener(name, (event) => { event.preventDefault(); over(true); });
}
document.addEventListener('dragleave', (event) => { if (!event.relatedTarget) over(false); });
document.addEventListener('drop', (event) => {
  event.preventDefault();
  over(false);
  const [file] = event.dataTransfer ? event.dataTransfer.files : [];
  if (file) {
    void useFile(file);
  } else {
    clearImage();
    setState('ready', `${t('readError')} \u00B7 ${t('scanMenu')}`);
  }
});

document.addEventListener('paste', (event) => {
  const files = event.clipboardData ? [...event.clipboardData.files] : [];
  const image = files.find((file) => file.type.startsWith('image/'));
  if (image) { event.preventDefault(); void useFile(image); }
});

// ------------------------------------------------------------------ start

/** Keep the name on one line: a little smaller in the languages where it is longer. */
function fitTitle() {
  const title = document.querySelector('h1');
  title.classList.remove('wraps');
  for (let size = 17; size >= 13; size -= 0.5) {
    title.style.fontSize = `${size}px`;
    if (title.scrollWidth <= title.clientWidth) return;
  }
  title.classList.add('wraps');
}

async function describePackage() {
  try {
    const info = await (await fetch('vendor/qrcode-barcode-scanner-wasm/build-info.json')).json();
    $('package-version').textContent = info.version;
    $('wasm-sha256').textContent = info.wasm.sha256;
  } catch {
    $('package-version').textContent = '';
  }
}

async function start() {
  fitTitle();
  addEventListener('resize', fitTitle);
  // A wide tab has the room to show the links and the versions; elsewhere they take a click.
  $('about').open = view === 'tab' && matchMedia('(min-width: 860px)').matches;
  if (params.get('request') && extension) fold(true);
  void describePackage();
  startWorker();
  const loaded = await ask({ type: 'load' });
  if (!loaded.ok) {
    clearImage();
    setState('error', failure(loaded));
    return;
  }
  $('engine-version').textContent = loaded.version;
  ready = true;
  const request = params.get('request');
  if (request && extension) {
    await takeRequest(request);
  } else if (current) {
    await scanCurrent();
  } else {
    setState('ready', '');
  }
}

void start();
