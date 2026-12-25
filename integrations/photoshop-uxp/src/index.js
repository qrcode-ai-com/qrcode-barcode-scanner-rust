// SPDX-License-Identifier: MIT
// The panel of the Photoshop plugin. Scan the document reads the composite image of the active
// document, Scan the selection the selection's bounding rectangle, through Photoshop's Imaging
// API; Scan an image file reads a file the user picks. The engine (engine.js) reads the pixels
// or the file in the panel, and each code is shown as text.
//
// For the test in test/uxp-panel.mjs the panel keeps the DOM contract of the other scanner pages
// of this repository: #result carries data-state and data-scan, #summary the sentence,
// .detection[data-symbology] .text each decoded text, and #report-json the report of the scan with
// data-scan and data-profile. Attributes are set with setAttribute, which UXP supports.
//
// The panel speaks Photoshop's language until another one is chosen. UXP documents `dir` but no
// CSS direction: each text carries its own direction, and .rtl in styles.css mirrors the layout.
import { direction, pixelSize, resolveLocale, textDirection, translate } from './i18n.js';
import { startEngine, scanFile, scanPixels } from './engine.js';
import { MAX_BYTES, SUPPORTED, imageFormat } from './image.js';
import { ReadError, readPixels } from './photoshop.js';
import { webTools } from './regions.js';
import { DEFAULT_PROFILE, PROFILES, describeDetections, finalState } from './results.js';

// Each scan may run this long before the engine stops it and says so. The scan runs on the
// plugin's thread, so the bound also bounds how long the panel waits.
export const BUDGET_MS = 20000;
export const FILE_TYPES = ['png', 'jpg', 'jpeg', 'webp', 'gif'];

const photoshop = require('photoshop');
const uxp = require('uxp');

const $ = (selector) => document.querySelector(selector);

const hostLocale = uxp.host?.uiLocale;
let locale = resolveLocale(hostLocale);
const t = (key, values) => translate(locale, key, values);

let status = ['loading', () => t('loading'), () => ''];
let scanNumber = 0;
let busy = true;
let lastItem = null;
let lastProfile = '';
let reportShown = false;

/** Put a sentence of the panel in a node, with the direction of the panel's language. */
function say(node, text) {
  node.textContent = text;
  node.dir = direction(locale);
  return node;
}

function applyLanguage() {
  const choice = $('#language').value || 'auto';
  const automatic = resolveLocale(hostLocale);
  locale = choice === 'auto' ? automatic : resolveLocale(choice);
  document.documentElement?.setAttribute('lang', locale);
  $('main').setAttribute('class', direction(locale));
  $('#language option[value="auto"]').textContent = `${t('auto')} · ${$(`#language option[value="${automatic}"]`).textContent}`;
  for (const node of document.querySelectorAll('[data-i18n]')) say(node, t(node.getAttribute('data-i18n')));
  for (const id of ['#language', '#profile']) $(id).dir = direction(locale);
  say($('#toggle-report'), t(reportShown ? 'hide' : 'show'));
  render();
  setState(...status);
  showTools(webTools(choice, hostLocale));
}

/** The QR Code AI pages of the reader's region, or nothing when the site has none for it. */
function showTools({ region, links }) {
  const list = $('#tool-links');
  while (list.firstChild) list.removeChild(list.firstChild);
  $('#tool-address').textContent = '';
  $('#web-tools').setAttribute('data-region', links.length ? region : '');
  $('#web-tools').style.display = links.length ? 'block' : 'none';
  for (const [label, url] of links) {
    const link = element('button', { class: 'quiet', type: 'button', role: 'link', lang: region, 'data-url': url }, label);
    link.dir = textDirection(label);
    link.addEventListener('click', () => openTool(url));
    list.appendChild(link);
  }
}

/**
 * The only call that leaves the panel. It takes an address of the region data, never a decoded
 * text, and Photoshop asks the reader before it opens the browser. When nothing opens, the panel
 * shows the address.
 */
async function openTool(url) {
  let failure;
  try {
    failure = await uxp.shell.openExternal(url, t('tools'));
  } catch (error) {
    failure = String(error?.message ?? error);
  }
  $('#tool-address').textContent = failure ? url : '';
}

function profile() {
  const value = $('#profile').value;
  return PROFILES.includes(value) ? value : DEFAULT_PROFILE;
}

function setBusy(value) {
  busy = value;
  for (const id of ['#scan-document', '#scan-selection', '#scan-file']) $(id).disabled = value;
}

function setState(state, summary, note = () => '') {
  status = [state, summary, note];
  $('#result').setAttribute('data-state', state);
  $('#result').setAttribute('data-scan', String(scanNumber));
  say($('#summary'), summary());
  say($('#note'), note());
}

function kindName(kind) {
  if (kind === 'gs1_digital_link') return 'GS1 Digital Link';
  if (kind === 'me_card') return t('contact') + ' (MECARD)';
  if (kind === 'v_card') return t('contact') + ' (vCard)';
  return t(kind);
}
const FORMAT_NAMES = { png: 'PNG', jpeg: 'JPEG', webp: 'WebP', gif: 'GIF' };

export function errorText(error) {
  const keys = { 'no-document': 'noDocument', 'no-selection': 'noSelection',
    unsupported: 'unsupported', 'too-large': 'tooLarge', engine: 'engineError', read: 'readError' };
  const detail = String(error?.detail ?? '');
  return t(keys[error?.kind] ?? 'scanError', {
    detail: error?.kind === 'unsupported' ? detail.toUpperCase() : detail,
  }).trim();
}

function element(tag, attributes = {}, text = null) {
  const node = document.createElement(tag);
  for (const [name, value] of Object.entries(attributes)) node.setAttribute(name, value);
  if (text !== null) node.textContent = text;
  return node;
}

function render() {
  const items = $('#items');
  while (items.firstChild) items.removeChild(items.firstChild);
  const report = $('#report-json');
  report.textContent = lastItem?.report ? JSON.stringify(lastItem.report, null, 2) : '';
  report.setAttribute('data-scan', lastItem?.report ? String(scanNumber) : '0');
  report.setAttribute('data-profile', lastItem?.report ? lastProfile : '');
  $('#toggle-report').disabled = !lastItem?.report;
  if (!lastItem?.report) return;
  const section = element('div', { class: 'item' });
  const heading = element('h2', {}, lastItem.heading());
  heading.dir = textDirection(lastItem.heading());
  section.appendChild(heading);
  const rows = describeDetections(lastItem.report, $('#expected').value);
  for (const row of rows) {
    const block = element('div', { class: 'detection', 'data-symbology': row.symbology });
    block.appendChild(say(element('p', { class: 'format' }), `${row.format} · ${kindName(row.kind)}`));
    const text = element('p', { class: 'text' }, row.shown);
    text.dir = textDirection(row.shown);
    block.appendChild(text);
    if (row.matches !== null) {
      block.appendChild(say(element('p', { class: `badge ${row.matches ? 'match' : 'differ'}` }), t(row.matches ? 'matches' : 'differs')));
    }
    if (row.hidden > 0) block.appendChild(say(element('p', { class: 'help' }), t('hidden', { count: row.hidden })));
    if (row.lossy) block.appendChild(say(element('p', { class: 'help' }), t('lossy')));
    section.appendChild(block);
  }
  items.appendChild(section);
}

// ------------------------------------------------------------------ reading

async function readDocument(area) {
  try {
    const pixels = await readPixels(photoshop, area, t(area === 'selection' ? 'scanSelection' : 'scanDocument'));
    const { width, height } = pixels;
    return { ...pixels, heading: () => `${t(area)} · ${pixelSize(locale, width, height)}` };
  } catch (error) {
    if (error instanceof ReadError) throw error;
    throw new ReadError('read', String(error?.message ?? error));
  }
}

async function readFile() {
  const file = await uxp.storage.localFileSystem.getFileForOpening({ types: FILE_TYPES });
  if (!file) return null;
  const bytes = new Uint8Array(await file.read({ format: uxp.storage.formats.binary }));
  const format = imageFormat(bytes);
  if (!SUPPORTED.includes(format)) throw new ReadError('unsupported', format);
  if (bytes.length > MAX_BYTES) throw new ReadError('too-large', bytes.length);
  return { bytes, heading: () => `${file.name} · ${FORMAT_NAMES[format]} · ${Math.ceil(bytes.length / 1024)} KiB` };
}

function summaryOf(state, report) {
  const count = report?.detections.length ?? 0;
  return t(state, { count });
}

async function scan(source) {
  if (busy) return;
  const chosen = profile();
  const before = status;
  scanNumber += 1;
  setBusy(true);
  setState('scanning', () => t('reading', { profile: chosen[0].toUpperCase() + chosen.slice(1) }));
  try {
    const item = source === 'file' ? await readFile() : await readDocument(source);
    if (!item) {
      // The file dialog was closed without a file: the panel shows what it showed before.
      setState(...before);
      return;
    }
    // Let the panel draw the reading state before the engine holds the thread.
    await new Promise((resolve) => setTimeout(resolve, 0));
    startEngineOnce();
    const report = item.bytes
      ? scanFile(item.bytes, chosen, BUDGET_MS)
      : scanPixels(item.rgba, item.width, item.height, chosen, BUDGET_MS);
    lastItem = { heading: item.heading, report };
    lastProfile = chosen;
    render();
    const state = finalState(report);
    const { scaled, width, height } = item;
    setState(state, () => summaryOf(state, report), () => scaled ? t('scaled', { width, height }) : '');
  } catch (error) {
    lastItem = null;
    render();
    setState('error', () => errorText(error?.kind ? error : { kind: 'scan', detail: String(error?.message ?? error) }));
  } finally {
    setBusy(false);
    // The button was off during the scan and lost the focus: the keyboard goes on from it.
    if ([null, undefined, document.body].includes(document.activeElement)) $(`#scan-${source}`).focus?.();
  }
}

// ------------------------------------------------------------------ start

class EngineError extends Error {
  constructor(detail) {
    super(detail);
    this.kind = 'engine';
    this.detail = detail;
  }
}

function startEngineOnce() {
  try {
    return startEngine();
  } catch (error) {
    throw new EngineError(String(error?.message ?? error));
  }
}

function start() {
  applyLanguage();
  $('#language').addEventListener('change', applyLanguage);
  try {
    const { version, engine } = startEngineOnce();
    const about = $('#about');
    about.setAttribute('data-package', engine.package);
    about.setAttribute('data-version', engine.version);
    about.setAttribute('data-wasm-sha256', engine.wasm_sha256);
    about.setAttribute('data-engine-version', version);
  } catch (error) {
    setState('error', () => errorText(error));
    return;
  }
  $('#scan-document').addEventListener('click', () => scan('document'));
  $('#scan-selection').addEventListener('click', () => scan('selection'));
  $('#scan-file').addEventListener('click', () => scan('file'));
  $('#expected').addEventListener('input', render);
  $('#toggle-report').addEventListener('click', () => {
    reportShown = !reportShown;
    $('#report-json').style.display = reportShown ? 'block' : 'none';
    say($('#toggle-report'), t(reportShown ? 'hide' : 'show'));
  });
  setBusy(false);
  setState('ready', () => '');
}

uxp.entrypoints.setup({ panels: { scanner: { show() {} } } });
// Entry point handlers must return within 300 ms; the engine starts after the panel shows.
setTimeout(start, 0);
