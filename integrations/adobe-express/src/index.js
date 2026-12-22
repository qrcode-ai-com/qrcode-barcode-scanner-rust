// SPDX-License-Identifier: MIT
// The panel of the add-on for Adobe Express. It asks Adobe Express for a PNG rendition of the current
// page, or of the first pages one after another, with the preview intent: the rendition is only
// read by the scanner, never shown, downloaded or shared. A file the user chooses is read the same
// way. The bytes go to the scanner worker (scanner-worker.js, the published engine inlined).
//
// Decoded text comes from the image, which anyone can make. It is shown as text; a whole http or
// https address is also a link, which opens only when it is clicked.
//
// For the test in test/express-panel.mjs the panel keeps the DOM contract of the other scanner
// pages of this repository: #result carries data-state and data-scan, #summary the sentence,
// .detection[data-symbology] .text each decoded text, and #report-json the report of the first
// image with data-scan and data-profile.
import addOnUISdk from 'https://express.adobe.com/static/add-on-sdk/sdk.js';
import { copyText, guardInterface } from './clipboard.js';
import { element, externalLink, noticeBox } from './dom.js';
import { formatAmount, formatNumber, resolveLocale, translate } from './i18n.js';
import { MAX_BYTES, MAX_PIXELS, MAX_SIDE, SUPPORTED, imageFormat } from './image.js';
import { matchRegion, populateChoices, updateTools } from './regions.js';
import {
  DEFAULT_PROFILE, PROFILES, combinedState, describeDetections, finalState, hasMoreCodes,
} from './results.js';
import { EngineError, StoppedError, scannerSource } from './scanner.js';

// Each image may be read this long before the engine stops at its next step and says so.
export const BUDGET_MS = 20000;
// The pages of a long document read by Scan first 20 pages.
export const MAX_PAGES = 20;
const SOURCE = 'https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust';
const FILE_FORMATS = 'PNG, JPG, JPEG, WebP, GIF';
const FORMAT_NAMES = { png: 'PNG', jpeg: 'JPEG', webp: 'WebP', gif: 'GIF' };
const PROFILE_NAMES = { full: 'Full', fast: 'Fast', frame: 'Frame' };
const PROFILE_KEYS = { full: 'profileFull', fast: 'profileFast', frame: 'profileFrame' };

const $ = (selector) => document.querySelector(selector);
const scanners = scannerSource(() => new Worker('scanner-worker.js'));

// ------------------------------------------------------------------ state

let scanNumber = 0;
// The scan in progress, or null.
let run = null;
// What the last scan ended with, and the messages of it that were closed.
let outcome = { state: 'loading', profile: '', items: [], pages: 0, failure: null, canceled: false, trigger: null };
let dismissed = new Set();

function profile() {
  const value = document.querySelector('input[name="profile"]:checked')?.value;
  return PROFILES.includes(value) ? value : DEFAULT_PROFILE;
}

// ------------------------------------------------------------------ language

let hostLocale = null;
let locale = 'en';
const t = (key, values) => translate(locale, key, values);
const labelOf = (item) => (typeof item.label === 'function' ? item.label() : item.label);
const fileHelp = () => t('fileHelp', { formats: FILE_FORMATS, size: formatAmount(locale, MAX_BYTES / 1024 / 1024, 'megabyte') });

function kindName(kind) {
  if (kind === 'gs1_digital_link') return 'GS1 Digital Link';
  if (kind === 'me_card' || kind === 'v_card') return t('contact') + (kind === 'me_card' ? ' (MECARD)' : ' (vCard)');
  return t(kind);
}

function describeProfile() {
  const value = profile();
  $('#profile').dataset.value = value;
  $('#profile-help').textContent = t(PROFILE_KEYS[value]);
}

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
  for (const node of document.querySelectorAll('.segments label')) node.title = t(PROFILE_KEYS[node.dataset.profile]);
  describeProfile();
  $('#file-help').textContent = fileHelp();
  $('#report-json').setAttribute('aria-label', t('show'));
  $('#source').replaceChildren(externalLink(SOURCE, SOURCE.slice('https://'.length), { title: t('newTab') }));
  showProgress();
  render();
}

// ------------------------------------------------------------------ messages

/** What to say about an image that could not be read, and what to do about it. */
function errorLines({ kind, detail }) {
  switch (kind) {
    case 'unsupported': {
      const name = detail === 'unknown' ? '' : ` (${String(detail).toUpperCase()})`;
      return [t('unsupported', { detail: name }), fileHelp(), t('convert')];
    }
    case 'too-large': return [t('tooLarge'), fileHelp()];
    case 'too-many-pixels':
      return [t('imageLimit', { side: formatNumber(locale, MAX_SIDE), total: formatNumber(locale, MAX_PIXELS / 1e6) })];
    case 'rendition': return [t('rendition'), t('retry')];
    case 'engine': return [t('engineError'), t('retry')];
    default: return [t('scanError'), t('convert')];
  }
}

function stateLines(state, used, found) {
  if (state === 'inconclusive') {
    // Frame is the quickest profile: after it, only the image can change.
    const quicker = { full: 'Fast', fast: 'Frame' }[used];
    return [t('inconclusive'), quicker ? t('tryProfile', { profile: quicker }) : t('tryLarger')];
  }
  // A page without a code is normal beside pages that have some: it needs no advice.
  return found ? [t('empty')] : [t('empty'), t(used === 'full' ? 'tryLarger' : 'tryFull')];
}

/** Everything the panel has to say about the last scan, besides the codes it found. */
function messagesOf({ canceled, failure, items, profile: used }) {
  const list = [];
  if (canceled) list.push({ key: 'canceled', tone: 'info', lines: [t('cancelled')] });
  if (failure) list.push({ key: 'failure', tone: 'negative', lines: errorLines(failure) });
  // Pages in the same situation share one message, which names them.
  const groups = new Map();
  for (const item of items) {
    const state = item.report ? finalState(item.report) : 'error';
    if (state === 'result') continue;
    const key = state === 'error' ? `error:${item.error.kind}:${item.error.kind === 'unsupported' ? item.error.detail : ''}` : state;
    if (!groups.has(key)) groups.set(key, { key, state, items: [] });
    groups.get(key).items.push(item);
  }
  const found = items.some((item) => item.report?.detections.length > 0);
  for (const { key, state, items: members } of groups.values()) {
    list.push({
      key,
      tone: state === 'error' ? 'negative' : state === 'inconclusive' ? 'warning' : 'info',
      lines: state === 'error' ? errorLines(members[0].error) : stateLines(state, used, found),
      detail: items.length === 1 ? headingOf(members[0]) : members.map(labelOf).join(', '),
      last: state === 'empty',
    });
  }
  return list.filter(({ key }) => !dismissed.has(key));
}

/** The image, its size, the profile and the time it took: enough to compare two profiles. */
function headingOf(item) {
  const parts = [labelOf(item)];
  if (item.report) {
    parts.push(FORMAT_NAMES[item.format] ?? item.format, formatAmount(locale, Math.max(1, item.size / 1000), 'kilobyte'));
    parts.push(PROFILE_NAMES[item.profile], formatAmount(locale, Math.max(item.ms / 1000, 0.01), 'second', { digits: item.ms < 1000 ? 2 : 1 }));
  }
  return parts.join(' · ');
}

/**
 * What to do when a code is missing after a scan of several pages. For a page that was not opened
 * since the document was loaded, Adobe Express draws the rendition from reduced copies of its
 * images, and thin bars blur. The rendition has its full width and height, so nothing tells which
 * pages are concerned: the advice is the same for all.
 */
function pagesHelp({ items, pages }) {
  if (pages < 2 || !items.some((item) => item.report)) return '';
  return t('unopened', { button: t('scanPage') });
}

const say = (text) => { $('#summary').textContent = text; };

/** Closing with a key brings the next control into view. With a pointer, the reader keeps their place. */
function closeMessage(key, box, pointer) {
  dismissed.add(key);
  const boxes = [...document.querySelectorAll('#result .notice')];
  const following = boxes[boxes.indexOf(box) + 1] ?? null;
  box.remove();
  const left = messagesOf(outcome).length > 0 || outcome.items.some((item) => item.report?.detections.length > 0);
  if (!left && !run) return clear();
  (following?.querySelector('.notice-close') ?? outcome.trigger ?? $('#scan-page')).focus({ preventScroll: pointer });
  return undefined;
}

const messageBox = (message) => noticeBox({
  ...message, closeLabel: t('close'), onClose: (box, pointer) => closeMessage(message.key, box, pointer),
});

// ------------------------------------------------------------------ results

function copyButton(value, name) {
  const button = element('button', { type: 'button', class: 'quiet copy', 'aria-label': `${t('copy')}: ${name}` }, t('copy'));
  button.addEventListener('click', () => copyFrom(button, value, name));
  return button;
}

async function copyFrom(button, value, name) {
  button.parentElement.parentElement.querySelector('.notice[data-notice="copy"]')?.remove();
  const copied = await copyText(value);
  if (!button.isConnected) return;
  if (!copied) {
    const box = noticeBox({
      key: 'copy', tone: 'negative', lines: [t('copyError')], closeLabel: t('close'),
      onClose: (node) => { node.remove(); button.focus(); },
    });
    button.parentElement.after(box);
    say(t('copyError'));
    return;
  }
  button.textContent = t('copied');
  button.removeAttribute('aria-label');
  button.dataset.copied = '';
  say(t('copied'));
  clearTimeout(button.timer);
  button.timer = setTimeout(() => {
    delete button.dataset.copied;
    button.textContent = t('copy');
    button.setAttribute('aria-label', `${t('copy')}: ${name}`);
  }, 2000);
}

function detectionRow(row, key) {
  const li = element('li', { class: 'detection', 'data-symbology': row.symbology });
  li.append(element('div', { class: 'detection-head' },
    element('p', { class: 'format' }, `${row.format} · ${kindName(row.kind)}`), copyButton(row.text, row.shown)));
  const text = element('p', { class: 'text', dir: 'auto' });
  // The address stays whole. The tooltip gives the one the browser opens, its host in ASCII.
  text.append(row.link ? externalLink(row.link, row.shown, { title: `${t('newTab')}: ${row.link}` }) : row.shown);
  li.append(text);
  if (row.matches !== null) {
    li.append(element('p', { class: `badge ${row.matches ? 'match' : 'differ'}` }, t(row.matches ? 'matches' : 'differs')));
  }
  const notes = [];
  if (row.hidden > 0) notes.push({ key: `${key}:hidden`, tone: 'warning', lines: [t('hidden', { count: row.hidden })] });
  if (row.lossy) notes.push({ key: `${key}:lossy`, tone: 'warning', lines: [t('lossy')] });
  for (const note of notes) if (!dismissed.has(note.key)) li.append(messageBox(note));
  return li;
}

function render() {
  const { state, items, profile: used } = outcome;
  $('#loading').hidden = state !== 'loading';
  const messages = messagesOf(outcome);
  $('#notices').replaceChildren(...messages.filter(({ last }) => !last).map(messageBox));
  $('#notes').replaceChildren(...messages.filter(({ last }) => last).map(messageBox));
  $('#unopened').textContent = pagesHelp(outcome);
  $('#unopened').hidden = $('#unopened').textContent === '';

  const found = items.reduce((sum, item) => sum + (item.report?.detections.length ?? 0), 0);
  $('#result-head').hidden = found === 0;
  $('#result-title').textContent = found === 0 ? '' : t('result', { count: found });
  $('#clear').hidden = run !== null;
  const expected = $('#expected').value;
  $('#items').replaceChildren(...items.flatMap((item, index) => {
    const rows = describeDetections(item.report, expected);
    if (rows.length === 0) return [];
    const section = element('section', { class: 'item' }, element('h3', { dir: 'auto' }, headingOf(item)));
    section.append(element('ul', { class: 'detections' }, ...rows.map((row) => detectionRow(row, `${index}:${row.index}`))));
    const more = { key: `${index}:more`, tone: 'warning', lines: [t('moreCodes', { count: rows.length })] };
    if (hasMoreCodes(item.report) && !dismissed.has(more.key)) section.append(messageBox(more));
    return [section];
  }));

  const read = items.find((item) => item.report) ?? null;
  $('#report').hidden = read === null;
  $('#report-image').textContent = read ? labelOf(read) : '';
  const report = $('#report-json');
  report.textContent = read ? JSON.stringify(read.report, null, 2) : '';
  report.dataset.scan = read ? String(scanNumber) : '0';
  report.dataset.profile = read ? used : '';
}

function setOutcome(next) {
  outcome = { ...outcome, ...next };
  $('#result').dataset.state = outcome.state;
  $('#result').dataset.scan = String(scanNumber);
  render();
}

function clear() {
  const { trigger } = outcome;
  dismissed = new Set();
  $('#report').open = false;
  setOutcome({ state: 'ready', items: [], pages: 0, failure: null, canceled: false });
  say('');
  (trigger ?? $('#scan-page')).focus();
}

// ------------------------------------------------------------------ a scan in progress

function showProgress() {
  const busy = run !== null;
  $('#actions').classList.toggle('waiting', busy);
  $('#progress').hidden = !busy;
  $('#profile').disabled = busy;
  for (const id of ['#scan-page', '#scan-document', '#choose-file']) $(id).disabled = busy || outcome.state === 'loading';
  if (!busy) return;
  $('#progress-label').textContent = t('reading', { profile: PROFILE_NAMES[run.profile] });
  const bar = $('#progress-bar');
  // One image has no measurable progress, so the bar only shows that the scan runs. Several pages do.
  const measured = run.total > 1;
  bar.classList.toggle('indeterminate', !measured);
  bar.firstElementChild.style.inlineSize = measured ? `${(run.done / run.total) * 100}%` : '';
  $('#progress-count').textContent = measured ? `${t('page')} ${formatNumber(locale, Math.min(run.done + 1, run.total))} / ${formatNumber(locale, run.total)}` : '';
  if (measured) {
    bar.setAttribute('aria-valuemin', '0');
    bar.setAttribute('aria-valuemax', String(run.total));
    bar.setAttribute('aria-valuenow', String(run.done));
    bar.setAttribute('aria-valuetext', $('#progress-count').textContent);
  } else {
    for (const name of ['aria-valuemin', 'aria-valuemax', 'aria-valuenow', 'aria-valuetext']) bar.removeAttribute(name);
  }
}

function cancel() {
  // The second click of a double click on a Scan button lands here: it is not meant to cancel.
  if (!run || performance.now() - run.started < 300) return;
  run.stop();
  scanners.stop();
}

/** Bring the results into view, inside the panel only. */
function reveal() {
  const box = $('#result').getBoundingClientRect();
  if (box.bottom <= window.innerHeight && box.top >= 0) return;
  const still = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  window.scrollBy({ top: box.top - 12, behavior: still ? 'auto' : 'smooth' });
}

// ------------------------------------------------------------------ reading images

// The rendition Adobe Express works on. It cannot be interrupted: after Cancel its result is
// dropped, and the next scan waits for it to end before asking for another one.
let rendition = Promise.resolve();

function renditions(current, options) {
  const { constants } = addOnUISdk;
  const asked = rendition.catch(() => {}).then(() => {
    if (run !== current) throw new StoppedError('the scan was canceled');
    return addOnUISdk.app.document.createRenditions(
      { format: constants.RenditionFormat.png, ...options }, constants.RenditionIntent.preview,
    );
  });
  rendition = asked;
  return asked;
}

const pageBytes = async (page) => new Uint8Array(await page.blob.arrayBuffer());

async function* currentPage(current) {
  const [page] = await renditions(current, { range: addOnUISdk.constants.Range.currentPage });
  if (page) yield { label: () => t('page'), bytes: await pageBytes(page) };
}

async function pageIds() {
  try {
    const pages = await addOnUISdk.app.document.getPagesMetadata({ range: addOnUISdk.constants.Range.entireDocument });
    return pages.map((page) => page.id);
  } catch {
    return null;
  }
}

/** The first pages, one rendition at a time: the bar can count them and Cancel can stop them. */
async function* firstPages(current) {
  const { Range } = addOnUISdk.constants;
  const label = (index) => () => `${t('page')} ${formatNumber(locale, index + 1)}`;
  const ids = (await pageIds())?.slice(0, MAX_PAGES);
  if (!ids) {
    const pages = (await renditions(current, { range: Range.entireDocument })).slice(0, MAX_PAGES);
    current.total = pages.length;
    for (const [index, page] of pages.entries()) yield { label: label(index), bytes: await pageBytes(page) };
    return;
  }
  current.total = ids.length;
  for (const [index, id] of ids.entries()) {
    try {
      const [page] = await renditions(current, { range: Range.specificPages, pageIds: [id] });
      yield { label: label(index), bytes: await pageBytes(page) };
    } catch (error) {
      if (error instanceof StoppedError) throw error;
      yield { label: label(index), error: { kind: 'rendition', detail: String(error?.message ?? error) } };
    }
  }
}

async function* chosenFile(file) {
  if (file.size > MAX_BYTES) {
    yield { label: file.name, error: { kind: 'too-large', detail: file.size } };
    return;
  }
  let bytes;
  try {
    bytes = new Uint8Array(await file.arrayBuffer());
  } catch (error) {
    yield { label: file.name, error: { kind: 'scan', detail: String(error?.message ?? error) } };
    return;
  }
  yield { label: file.name, bytes };
}

function scanFailure(error) {
  const detail = String(error?.message ?? error);
  if (error instanceof EngineError) return { kind: 'engine', detail };
  return { kind: /\[QRS-00[23]\]/.test(detail) ? 'too-many-pixels' : 'scan', detail };
}

async function readImage({ label, bytes, error = null }, used) {
  const item = { label, profile: used, format: '', size: 0, ms: 0, report: null, error };
  if (error) return item;
  item.format = imageFormat(bytes);
  item.size = bytes.length;
  if (!SUPPORTED.includes(item.format)) return { ...item, error: { kind: 'unsupported', detail: item.format } };
  const started = performance.now();
  try {
    const message = { type: 'scan', bytes: bytes.buffer, profile: used, budgetMs: BUDGET_MS };
    const { report } = await scanners.engine().call(message, [bytes.buffer]);
    return { ...item, report, ms: performance.now() - started };
  } catch (failure) {
    if (failure instanceof StoppedError) throw failure;
    return { ...item, error: scanFailure(failure) };
  }
}

async function scan(source, trigger) {
  if (run) return;
  scanNumber += 1;
  dismissed = new Set();
  const current = { profile: profile(), started: performance.now(), done: 0, total: 1, stop: null };
  const stopped = new Promise((_, reject) => { current.stop = () => reject(new StoppedError('the scan was canceled')); });
  stopped.catch(() => {});
  const orStop = (promise) => Promise.race([promise, stopped]);
  run = current;
  const items = [];
  setOutcome({ state: 'scanning', profile: current.profile, items, pages: 0, failure: null, canceled: false, trigger });
  showProgress();
  $('#cancel').focus({ preventScroll: true });
  say(t('reading', { profile: PROFILE_NAMES[current.profile] }));

  let canceled = false;
  let failure = null;
  try {
    await orStop(scanners.engine().ready);
    const images = source(current);
    for (;;) {
      const { value: image, done } = await orStop(images.next());
      if (done) break;
      showProgress();
      items.push(await orStop(readImage(image, current.profile)));
      current.done += 1;
      if (current.done < current.total) {
        showProgress();
        render();
      }
    }
  } catch (error) {
    if (error instanceof StoppedError) canceled = true;
    else failure = { kind: error instanceof EngineError ? 'engine' : 'rendition', detail: String(error?.message ?? error) };
  }

  run = null;
  // The worker that Cancel ended is replaced now, so that the next scan does not wait for it.
  if (canceled) scanners.engine();
  const state = canceled ? 'canceled' : failure ? 'error' : items.length === 0 ? 'empty' : combinedState(items);
  if (state === 'empty' && items.length === 0) failure = { kind: 'rendition', detail: 'no page' };
  setOutcome({ state: failure ? 'error' : state, items, pages: current.total, failure, canceled });
  showProgress();
  const lines = messagesOf(outcome).flatMap((message) => message.lines);
  if (!$('#result-head').hidden) lines.unshift($('#result-title').textContent);
  say([...lines, pagesHelp(outcome)].filter(Boolean).join(' '));
  // Cancel is gone: give the focus back, unless the user moved it elsewhere meanwhile.
  if ([null, document.body, $('#cancel')].includes(document.activeElement)) trigger.focus({ preventScroll: true });
  reveal();
}

// ------------------------------------------------------------------ start

function applyTheme(theme) {
  document.documentElement.dataset.theme = theme === 'dark' ? 'dark' : 'light';
}

let comparison = 0;
function compareExpected() {
  render();
  clearTimeout(comparison);
  comparison = setTimeout(() => {
    const rows = outcome.items.flatMap((item) => describeDetections(item.report, $('#expected').value));
    say(rows.filter((row) => row.matches !== null)
      .map((row) => `${row.format}: ${t(row.matches ? 'matches' : 'differs')}`).join(', '));
  }, 700);
}

async function loadEngine() {
  try {
    const { version, engine } = await scanners.engine().ready;
    const about = $('#about');
    about.dataset.package = engine.package;
    about.dataset.version = engine.version;
    about.dataset.wasmSha256 = engine.wasm_sha256;
    about.dataset.engineVersion = version;
    if (outcome.state === 'loading') setOutcome({ state: 'ready' });
  } catch (error) {
    // The buttons stay usable: the next scan starts a new worker.
    if (outcome.state !== 'loading') return;
    setOutcome({ state: 'error', failure: { kind: 'engine', detail: String(error?.message ?? error) } });
    say(messagesOf(outcome).flatMap((message) => message.lines).join(' '));
  }
  showProgress();
}

async function main() {
  guardInterface();
  for (const input of document.querySelectorAll('input[name="profile"]')) input.addEventListener('change', describeProfile);
  $('#expected').addEventListener('input', compareExpected);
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

  $('#scan-page').addEventListener('click', (event) => scan(currentPage, event.currentTarget));
  $('#scan-document').addEventListener('click', (event) => scan(firstPages, event.currentTarget));
  $('#choose-file').addEventListener('click', () => $('#file').click());
  $('#file').addEventListener('change', (event) => {
    const [file] = event.target.files;
    event.target.value = '';
    if (file) scan(() => chosenFile(file), $('#choose-file'));
  });
  $('#cancel').addEventListener('click', cancel);
  document.addEventListener('keydown', (event) => { if (event.key === 'Escape') cancel(); });
  $('#clear').addEventListener('click', clear);
  await loadEngine();
}

main();
