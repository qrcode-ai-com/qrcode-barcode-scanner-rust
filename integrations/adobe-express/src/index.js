// SPDX-License-Identifier: MIT
// The panel of the Adobe Express add-on. It asks Adobe Express for a PNG rendition of the current
// page or of every page, with the preview intent: the rendition is only read by the scanner, never
// shown, downloaded or shared. A file the user chooses is read the same way. The bytes go to the
// scanner worker (scanner-worker.js, the published engine inlined), and the panel shows each code
// as text.
//
// For the test in test/express-panel.mjs the panel keeps the DOM contract of the other scanner
// pages of this repository: #result carries data-state and data-scan, #summary the sentence,
// .detection[data-symbology] .text each decoded text, and #report-json the report of the first
// image with data-scan and data-profile.
import addOnUISdk from 'https://express.adobe.com/static/add-on-sdk/sdk.js';
import { matchRegion, populateChoices, updateTools } from './regions.js';
import { resolveLocale, translate } from './i18n.js';
import { MAX_BYTES, SUPPORTED, imageFormat } from './image.js';
import { DEFAULT_PROFILE, PROFILES, combinedState, describeDetections } from './results.js';

// Each scan may run this long before the engine stops it and says so.
export const BUDGET_MS = 20000;
// The pages of a long document read by Scan all pages, from the first one.
export const MAX_PAGES = 20;

const $ = (selector) => document.querySelector(selector);

// ------------------------------------------------------------------ the scanner worker

const worker = new Worker('scanner-worker.js');
const pending = new Map();
let nextId = 0;
worker.onmessage = (event) => {
  const waiting = pending.get(event.data?.id);
  if (!waiting) return;
  pending.delete(event.data.id);
  if (event.data.ok) waiting.resolve(event.data);
  else waiting.reject(new Error(event.data.error));
};
worker.onerror = (event) => {
  const error = new Error(event.message || 'the scanner worker stopped');
  for (const waiting of pending.values()) waiting.reject(error);
  pending.clear();
};
function call(message, transfer = []) {
  return new Promise((resolve, reject) => {
    nextId += 1;
    pending.set(nextId, { resolve, reject });
    worker.postMessage({ ...message, id: nextId }, transfer);
  });
}

// ------------------------------------------------------------------ state

let scanNumber = 0;
let busy = true;
let lastItems = [];
let lastProfile = '';

function profile() {
  const value = document.querySelector('input[name="profile"]:checked')?.value;
  return PROFILES.includes(value) ? value : DEFAULT_PROFILE;
}

function setBusy(value) {
  busy = value;
  for (const id of ['#scan-page', '#scan-document', '#file']) $(id).disabled = value;
  $('#choose-file').setAttribute('aria-disabled', String(value));
}

let hostLocale = null;
let locale = 'en';
let summaryText = () => t('loading');
const t = (key, values) => translate(locale, key, values);

function applyLocale() {
  const selection = $('#language').value || hostLocale;
  locale = resolveLocale(selection);
  updateTools(selection);
  document.documentElement.lang = locale;
  document.documentElement.dir = ['ar', 'he'].includes(locale) ? 'rtl' : 'ltr';
  document.title = t('title');
  const automatic = matchRegion(hostLocale) || resolveLocale(hostLocale);
  const detected = new Intl.DisplayNames([locale], { type: 'language' }).of(automatic);
  $('#language').options[0].textContent = t('auto') + ' · ' + detected;
  for (const node of document.querySelectorAll('[data-i18n]')) node.textContent = t(node.dataset.i18n);
  $('#summary').textContent = summaryText();
  render();
}

function setState(state, summary) {
  summaryText = summary;
  $('#result').dataset.state = state;
  $('#result').dataset.scan = String(scanNumber);
  $('#summary').textContent = summaryText();
}

const FORMAT_NAMES = { png: 'PNG', jpeg: 'JPEG', webp: 'WebP', gif: 'GIF' };
function kindName(kind) {
  if (kind === 'gs1_digital_link') return 'GS1 Digital Link';
  if (kind === 'me_card' || kind === 'v_card') return t('contact') + (kind === 'me_card' ? ' (MECARD)' : ' (vCard)');
  return t(kind);
}

function errorText(error) {
  if (error?.kind === 'too-large') return t('tooLarge');
  if (error?.kind === 'unsupported') return t('unsupported', { detail: String(error.detail).toUpperCase() });
  const key = error?.kind === 'rendition' ? 'rendition' : error?.kind === 'engine' ? 'engineError' : 'scanError';
  return t(key, { detail: error?.detail ?? '' });
}

function element(tag, attributes = {}, text = null) {
  const node = document.createElement(tag);
  for (const [name, value] of Object.entries(attributes)) node.setAttribute(name, value);
  if (text !== null) node.textContent = text;
  return node;
}

function render() {
  const items = $('#items');
  items.replaceChildren();
  const expected = $('#expected').value;
  for (const item of lastItems) {
    const section = element('section', { class: 'item' });
    const label = typeof item.label === 'function' ? item.label() : item.label;
    if (!item.report) {
      section.append(element('h2', { dir: 'auto' }, label), element('p', { class: 'error' }, errorText(item.error)));
      items.append(section);
      continue;
    }
    const heading = `${label}: ${FORMAT_NAMES[item.format] ?? item.format}, ${Math.ceil(item.bytes / 1024)} KiB`;
    section.append(element('h2', { dir: 'auto' }, heading));
    const rows = describeDetections(item.report, expected);
    if (rows.length === 0) section.append(element('p', { class: 'help' }, t('empty')));
    const list = element('ul', { class: 'detections' });
    for (const row of rows) {
      const li = element('li', { class: 'detection', 'data-symbology': row.symbology });
      li.append(element('p', { class: 'format' }, `${row.format} · ${kindName(row.kind)}`));
      li.append(element('p', { class: 'text', dir: 'auto' }, row.shown));
      if (row.matches !== null) {
        li.append(element('p', { class: `badge ${row.matches ? 'match' : 'differ'}` }, t(row.matches ? 'matches' : 'differs')));
      }
      if (row.hidden > 0) {
        li.append(element('p', { class: 'help' }, t('hidden', { count: row.hidden })));
      }
      if (row.lossy) li.append(element('p', { class: 'help' }, t('lossy')));
      list.append(li);
    }
    section.append(list);
    items.append(section);
  }
  const firstItem = lastItems.find((item) => item.report);
  const first = firstItem?.report ?? null;
  $('#report-image').textContent = typeof firstItem?.label === 'function' ? firstItem.label() : firstItem?.label ?? '';
  const report = $('#report-json');
  report.textContent = first ? JSON.stringify(first, null, 2) : '';
  report.dataset.scan = first ? String(scanNumber) : '0';
  report.dataset.profile = first ? lastProfile : '';
}

// ------------------------------------------------------------------ reading images

async function renditions(range, label) {
  const { constants } = addOnUISdk;
  const pages = await addOnUISdk.app.document.createRenditions(
    { range, format: constants.RenditionFormat.png },
    constants.RenditionIntent.preview,
  );
  return Promise.all(pages.slice(0, MAX_PAGES).map(async (page, index) => ({
    label: () => label(index), bytes: new Uint8Array(await page.blob.arrayBuffer()),
  })));
}

async function scanOne({ label, bytes }, chosen) {
  const format = imageFormat(bytes);
  const size = bytes.length;
  if (!SUPPORTED.includes(format)) return { label, format, bytes: size, report: null, error: { kind: 'unsupported', detail: format } };
  if (size > MAX_BYTES) return { label, format, bytes: size, report: null, error: { kind: 'too-large', detail: size } };
  try {
    const { report } = await call({ type: 'scan', bytes: bytes.buffer, profile: chosen, budgetMs: BUDGET_MS }, [bytes.buffer]);
    return { label, format, bytes: size, report, error: null };
  } catch (error) {
    return { label, format, bytes: size, report: null, error: { kind: 'scan', detail: String(error?.message ?? error) } };
  }
}

async function scan(source) {
  if (busy) return;
  const chosen = profile();
  scanNumber += 1;
  setBusy(true);
  setState('scanning', () => t('reading', { profile: chosen[0].toUpperCase() + chosen.slice(1) }));
  lastItems = [];
  render();
  let images;
  try {
    images = await source();
  } catch (error) {
    lastItems = [];
    render();
    setState('error', () => errorText({ kind: 'rendition', detail: String(error?.message ?? error) }));
    setBusy(false);
    return;
  }
  const items = [];
  for (const image of images) items.push(await scanOne(image, chosen));
  lastItems = items;
  lastProfile = chosen;
  const state = images.length === 0 ? 'empty' : combinedState(items);
  const count = items.reduce((sum, item) => sum + (item.report?.detections.length ?? 0), 0);
  render();
  setState(state, () => state === 'error' ? errorText(items[0]?.error) : t(state, { count }));
  setBusy(false);
}

// ------------------------------------------------------------------ start

function applyTheme(theme) {
  document.documentElement.dataset.theme = theme === 'dark' ? 'dark' : 'light';
}

async function main() {
  for (const input of document.querySelectorAll('input[name="profile"]')) {
    input.addEventListener('change', () => { $('#profile').dataset.value = profile(); });
  }
  $('#expected').addEventListener('input', render);
  const selector = $('#language');
  populateChoices(selector);
  selector.addEventListener('change', applyLocale);
  await addOnUISdk.ready;
  hostLocale = addOnUISdk.app.ui.locale;
  applyLocale();
  addOnUISdk.app.on('localechange', (data) => {
    hostLocale = data?.locale ?? addOnUISdk.app.ui.locale;
    applyLocale();
  });
  applyTheme(addOnUISdk.app.ui.theme);
  addOnUISdk.app.on('themechange', (data) => applyTheme(data.theme));
  try {
    const { version, engine } = await call({ type: 'init' });
    const about = $('#about');
    about.dataset.package = engine.package;
    about.dataset.version = engine.version;
    about.dataset.wasmSha256 = engine.wasm_sha256;
    about.dataset.engineVersion = version;
  } catch (error) {
    setState('error', () => errorText({ kind: 'engine', detail: String(error?.message ?? error) }));
    return;
  }
  const { Range } = addOnUISdk.constants;
  $('#scan-page').addEventListener('click', () => scan(() => renditions(Range.currentPage, () => t('page'))));
  $('#scan-document').addEventListener('click', () => scan(() => renditions(Range.entireDocument, (index) => `${t('page')} ${index + 1}`)));
  $('#file').addEventListener('change', (event) => {
    const [file] = event.target.files;
    event.target.value = '';
    if (file) scan(async () => [{ label: file.name, bytes: new Uint8Array(await file.arrayBuffer()) }]);
  });
  setBusy(false);
  setState('ready', () => '');
}

main();
