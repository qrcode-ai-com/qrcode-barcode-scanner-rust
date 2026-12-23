// The page around the scanner: the gallery, the picture with its outlines, one card per code.
//
// It knows nothing of where the engine and the pictures come from, nor of the language of the page.
// The caller hands it all three, so the same file runs in the Vite example, in each of its languages,
// and, joined to another loader, in the CodePen demo.
//
// Three rules hold everywhere below. Decoded text is written as text, never as markup. A decoded
// address opens only when the visitor presses Open, and only when the whole text is one http or
// https address. A card shows the fields the report states and adds no meaning of its own.
import { clearOutlines, drawOutlines, orientationOf } from './outlines.js';
import { colourOf } from './colour.js';

const MATRIX = ['qr_code', 'micro_qr_code', 'rectangular_micro_qr_code', 'data_matrix', 'aztec',
  'pdf417', 'maxi_code'];

const MAX_BYTES = 32 * 1024 * 1024;
// The page of the guide for an image that gave no code.
const GUIDE = 'https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/fix-a-code/code-not-scanning';

// An empty image of the size of the small pictures.
const NO_PICTURE = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='480' height='320'/%3E";

// One line drawing per kind of content, in a 24 pixel square.
const ICONS = {
  link: 'M9.5 14.5l5-5M8 11l-2.2 2.2a3.5 3.5 0 0 0 5 5L13 16M16 13l2.2-2.2a3.5 3.5 0 0 0-5-5L11 8',
  wifi: 'M3.5 9.5a12.5 12.5 0 0 1 17 0M6.5 13a8 8 0 0 1 11 0M9.5 16.4a3.6 3.6 0 0 1 5 0M12 19.5h.01',
  product: 'M4 6v12M7.5 6v12M11 6v12M13.5 6v12M17 6v12M20 6v12',
  contact: 'M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8M4.5 20a7.5 7.5 0 0 1 15 0',
  mail: 'M4 6.5h16v11H4zM4 7l8 6 8-6',
  phone: 'M7.5 4H5a1 1 0 0 0-1 1 15 15 0 0 0 15 15 1 1 0 0 0 1-1v-2.5l-4-1.5-1.8 1.8a12 12 0 0 1-5-5L11 10z',
  message: 'M4 5h16v11h-8l-4 3.5V16H4z',
  place: 'M12 20.5s6.5-6 6.5-10.8a6.5 6.5 0 0 0-13 0C5.5 14.5 12 20.5 12 20.5M12 12a2.3 2.3 0 1 0 0-4.6 2.3 2.3 0 0 0 0 4.6',
  date: 'M5 6.5h14V19H5zM5 10.5h14M8.5 4v4M15.5 4v4',
  payment: 'M12 20a8 8 0 1 0 0-16 8 8 0 0 0 0 16M14.5 9.5c-.6-.9-1.5-1.2-2.5-1.2-1.4 0-2.5.7-2.5 1.8 0 2.6 5 1.2 5 3.8 0 1.1-1.1 1.8-2.5 1.8-1.1 0-2-.4-2.5-1.3M12 6.8v10.4',
  text: 'M5 7h14M5 12h14M5 17h9',
};

const SVG = 'http://www.w3.org/2000/svg';

function element(tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

function icon(name) {
  const svg = document.createElementNS(SVG, 'svg');
  const path = document.createElementNS(SVG, 'path');
  svg.setAttribute('viewBox', '0 0 24 24');
  svg.setAttribute('aria-hidden', 'true');
  path.setAttribute('d', ICONS[name]);
  svg.append(path);
  return svg;
}

function emptyCard() {
  const card = element('li', 'card empty');
  card.setAttribute('aria-hidden', 'true');
  return card;
}

const record = (value) => (value !== null && typeof value === 'object' ? value : {});
const list = (value) => (Array.isArray(value) ? value : []);
const calm = () => window.matchMedia('(prefers-reduced-motion: reduce)').matches;
// A text with its {names} filled in. What goes in is never read as part of the text.
const filled = (text, values) => text.replace(/\{(\w+)\}/g, (whole, name) => String(values[name] ?? whole));

// The address of a decoded text that is one whole http or https address, and nothing else.
function webAddress(text) {
  if (!/^https?:\/\/[^\s\u0000-\u001f\u007f]+$/i.test(text)) return null;
  try { return new URL(text); } catch { return null; }
}

// The logo stands beside links to this exact origin only: not to a name that looks like it, and
// not to the short-link host qrc-ai.com, whose links can lead anywhere.
const HOME = 'https://qrcode-ai.com';

// The list is complete when the time budget cut nothing and no capacity left a read or a content
// out. Only then does an empty list prove that the image holds no code this profile can read.
function isComplete(report) {
  const trace = record(report.trace);
  const saturation = record(trace.saturation);
  return trace.budget_exhausted === false && saturation.reads === false
    && saturation.detections === false;
}

// What a card says about the content, from the payload the report states and nothing else:
// [icon, title, fields, note], a field being [label, value, key]. An unknown kind is plain text.
function describeContent(detection, words) {
  const payload = record(detection.payload);
  const fields = [];
  const labelled = (label, value, key = null) => {
    if ((typeof value === 'string' && value !== '') || typeof value === 'number') {
      fields.push([label, String(value), key]);
    }
  };
  const field = (key, value) => labelled(words.fields[key], value, key);
  switch (payload.kind) {
    case 'url':
      return ['link', words.kinds.url, fields];
    case 'wifi':
      field('network', payload.ssid);
      field('password', payload.password);
      field('security', payload.security);
      if (payload.hidden === true) field('hidden', words.fields.yes);
      return ['wifi', words.kinds.wifi, fields];
    case 'gs1':
    case 'gs1_digital_link': {
      // A number that a region or a company assigned for its own use is no product number.
      const own = words.unique[payload.restricted_circulation];
      // The digits of a retail barcode are the number: they are not repeated as a field.
      if (!own && !/^\d+$/.test(record(detection.content).text)) field('gtin', payload.gtin);
      // The elements a label carries most often have a name, by their application identifier. A date is
      // the six digits of the code, year first: the card does not guess its century.
      for (const { ai, value } of list(payload.elements).map(record)) {
        if (ai !== '01') labelled(words.elements[ai] ?? filled(words.element, { ai }), value);
      }
      if (payload.conformant === false) field('check', list(payload.issues)[0]);
      if (payload.kind === 'gs1_digital_link') return ['link', words.kinds.digitalLink, fields];
      if (own) return ['product', words.kinds.internal, fields, own];
      return ['product', payload.gtin ? words.kinds.product : words.kinds.gs1, fields];
    }
    case 'me_card':
      field('name', payload.name);
      field('phone', payload.tel);
      field('email', payload.email);
      field('address', payload.url);
      return ['contact', words.kinds.contact, fields];
    case 'v_card':
      return ['contact', words.kinds.contact, fields];
    case 'v_event':
      return ['date', words.kinds.event, fields];
    case 'email':
      field('to', payload.to);
      field('subject', payload.subject);
      field('message', payload.body);
      return ['mail', words.kinds.email, fields];
    case 'sms':
      field('number', payload.number);
      field('message', payload.body);
      return ['message', words.kinds.sms, fields];
    case 'tel':
      field('number', payload.number);
      return ['phone', words.kinds.tel, fields];
    case 'geo':
      field('latitude', payload.lat);
      field('longitude', payload.lon);
      return ['place', words.kinds.geo, fields];
    case 'crypto':
      field('scheme', payload.scheme);
      field('address', payload.address);
      field('amount', payload.amount);
      return ['payment', words.kinds.payment, fields];
    default:
      return ['text', words.kinds.text, fields];
  }
}

// The clipboard API first. A frame that refuses it still allows the older command.
async function copyText(text) {
  try {
    await navigator.clipboard.writeText(text);
  } catch {
    const focused = document.activeElement;
    const area = element('textarea', 'offstage');
    area.value = text;
    document.body.append(area);
    area.select();
    const exact = (event) => { // a text area changes line ends: hand over the text itself
      event.clipboardData.setData('text/plain', text);
      event.preventDefault();
    };
    document.addEventListener('copy', exact);
    const done = document.execCommand('copy');
    document.removeEventListener('copy', exact);
    area.remove();
    focused?.focus({ preventScroll: true });
    if (!done) throw new Error('the browser refused the copy');
  }
}

// The bytes of a picture of the gallery, once they are known to be that picture. A preview that went
// to sleep can answer with a web page in its place: that is a picture that did not load, never one
// the scanner refused.
async function openPicture(address, sha256, words) {
  let response;
  let blob;
  try {
    response = await fetch(address);
    blob = await response.blob();
  } catch {
    throw new Error(words.causes.unreachable);
  }
  if (!response.ok) throw new Error(filled(words.causes.status, { status: response.status }));
  if (!blob.type.startsWith('image/')) throw new Error(words.causes.type);
  if (globalThis.crypto?.subtle) { // browsers offer it on https and on this computer only
    const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', await blob.arrayBuffer()));
    const found = [...digest].map((byte) => byte.toString(16).padStart(2, '0')).join('');
    if (found !== sha256) throw new Error(words.causes.changed);
  }
  return blob;
}

// engine: a promise of { scan(bytes, profile) }, which resolves to { ok: true, report, ms } or
//   { ok: false, phase: 'load' or 'scan', error: { name, message, code, qrs } }.
// pictureUrl(name, small): the address of a picture of the gallery.
// words: what the page says, `script` in examples/web-vite/texts, in the language of that tag.
export function startPage({ engine, pictureUrl, words, language }) {
  const byId = (id) => document.getElementById(id);
  const root = document.documentElement;
  const view = {
    scanner: byId('scanner'), stage: byId('drop-zone'), photo: byId('photo'),
    image: byId('preview-image'), outlines: byId('outlines'), tags: byId('outline-tags'),
    file: byId('file'), paste: byId('paste'), hint: byId('hint'), gallery: byId('gallery'),
    result: byId('result'), headline: byId('headline'), detail: byId('detail'),
    cards: byId('detections'), next: byId('next'), notice: byId('notice'), choices: byId('profile-choice'),
    profile: byId('profile'), profileHint: byId('profile-hint'),
    report: byId('report-details'), json: byId('report-json'),
    compare: byId('compare'), compareStatus: byId('compare-status'), compareTable: byId('compare-table'),
  };
  let ready = null; // the engine, once it has loaded
  let failed = false; // it did not load, and will not before the page is reloaded
  let scans = 0; // scans started; a reply is shown only while its scan is the latest
  let chosen = null; // what to scan: { name, scene, alt, open(), unread(error) }
  let shown = null; // the one whose image is on the page
  let previewUrl = null;
  let compared = null; // the picture the comparison table is about

  // The digits 0 to 9 in every language, as the codes on the page write them.
  const digits = { useGrouping: false, numberingSystem: 'latn' };
  const numbers = new Intl.NumberFormat(language, digits);
  const tenths = new Intl.NumberFormat(language, { ...digits, minimumFractionDigits: 1, maximumFractionDigits: 1 });
  const rules = new Intl.PluralRules(language);
  const counted = (forms, count) => filled(forms[rules.select(count)] ?? forms.other, { count: numbers.format(count) });
  const duration = (ms) => (ms < 1000 ? filled(words.ms, { value: numbers.format(Math.round(ms)) }) : filled(words.seconds, { value: tenths.format(ms / 1000) }));
  // The name people know a format by. A format without one shows the report's own name.
  const formatOf = ({ symbology }) => words.formats[symbology] ?? String(symbology);

  // One place writes the result region: its state, what it says, the cards and the report.
  function show(state, headline, detail = '', { cards = null, next = null, report = null, keep = false, error, code } = {}) {
    view.scanner.dataset.state = state;
    view.result.dataset.state = state;
    view.result.dataset.scan = String(scans);
    for (const [name, value] of Object.entries({ error, code })) {
      if (value) view.result.dataset[name] = value; else delete view.result.dataset[name];
    }
    view.headline.textContent = headline;
    view.detail.textContent = detail === '' ? '' : ` ${detail}`;
    if (keep) return; // the cards and the report of the same picture stay until the new ones
    view.json.textContent = report === null ? '' : JSON.stringify(report, null, 2);
    view.report.hidden = report === null;
    clearOutlines(view.outlines, view.tags);
    // While the first cards are on their way, two empty ones hold their place: the page does not jump.
    const pending = state === 'loading' || state === 'scanning';
    view.cards.replaceChildren(...(cards ?? (pending ? [emptyCard(), emptyCard()] : [])));
    view.next.hidden = next === null;
    view.next.replaceChildren(...(next ?? []));
  }

  // What to do when a picture gave no code: the search that goes further, when there is one, then
  // a better picture, then a picture of the gallery that works.
  function nextSteps(source, profile) {
    const steps = element('ul');
    const step = (text, label, action) => {
      const row = element('li', '', text);
      if (label) {
        const button = element('button', 'button', label);
        button.type = 'button';
        button.addEventListener('click', action);
        row.append(element('br'), button);
      }
      steps.append(row);
    };
    if (profile !== 'full') {
      step(profile === 'frame' ? words.next.frame : words.next.fast, words.next.thorough, () => selectProfile('full'));
    }
    if (source.scene === null) {
      step(words.next.closer, words.next.another, () => view.file.click());
      const why = element('a', '', words.next.guideName);
      why.href = GUIDE;
      why.target = '_blank';
      why.rel = 'noopener';
      why.hreflang = 'en';
      const row = element('li', '', words.next.guide);
      row.append(why, words.next.guideEnd);
      steps.append(row);
    }
    const sample = view.gallery.querySelector('[data-picture]');
    if (source.scene !== sample.dataset.picture) {
      step(words.next.sample, filled(words.next.scan, { name: sample.dataset.name }), () => choosePicture(sample, true));
    }
    return steps.children.length === 0 ? null : [element('h3', '', words.next.title), steps];
  }

  // The card under the pointer or the focus and its outline light up together; the rest steps back.
  function pointAt(index) {
    for (const layer of [view.outlines, view.tags]) {
      for (const node of layer.querySelectorAll('[data-code]')) {
        node.classList.toggle('dim', index !== null && node.dataset.code !== String(index));
        node.classList.toggle('lit', node.dataset.code === String(index));
      }
    }
    for (const card of view.cards.children) {
      card.classList.toggle('lit', card.dataset.code === String(index));
    }
  }

  // A thing that scrolls under a pointer at rest is not pointed at: only a movement counts.
  function pointsTo(node, index) {
    node.addEventListener('pointermove', (event) => {
      if (event.pointerType !== 'touch' && (event.movementX !== 0 || event.movementY !== 0)) pointAt(index);
    });
    node.addEventListener('pointerleave', () => pointAt(null));
    // Chrome puts a shape that listens to the focus on the way of the Tab key, without a name.
    if (node instanceof SVGElement) return;
    node.addEventListener('focusin', () => pointAt(index));
    node.addEventListener('focusout', () => pointAt(null));
  }

  // what: the key of what is copied, in `copies` for the name of the button and in `saidCopied` for
  // the sentence that a screen reader says.
  function copyButton(text, source, label, what, number) {
    const button = element('button', 'button copy');
    const said = element('span', '', label);
    let timer = null;
    button.type = 'button';
    button.append(said, element('span', 'offstage', filled(words.copies[what], { number })));
    button.addEventListener('click', async () => {
      let done = true;
      try { await copyText(text); } catch { done = false; }
      if (!done) getSelection().selectAllChildren(source);
      button.dataset.done = String(done);
      said.textContent = done ? words.copied : words.notCopied;
      view.notice.textContent = done ? filled(words.saidCopied[what], { number }) : words.copyRefused;
      clearTimeout(timer);
      timer = setTimeout(() => {
        delete button.dataset.done;
        said.textContent = label;
        view.notice.textContent = '';
      }, 2000);
    });
    return button;
  }

  // One card: what the content is, the format, the exact text and what can be done with it. With
  // several codes, the number on the card is the one beside its outline.
  function renderCard(detection, index, detections, report) {
    const text = record(detection.content).text;
    const known = typeof text === 'string' && text !== '';
    const [picture, title, fields, note] = known ? describeContent(detection, words) : ['text', words.kinds.none, []];
    const places = list(detection.occurrences).length;
    const card = element('li', `card ${MATRIX.includes(detection.symbology) ? 'matrix' : 'linear'}`);
    card.dataset.code = String(index + 1);
    card.tabIndex = -1;
    card.style.setProperty('--turn', String(Math.min(index, 7)));

    const head = element('div', 'card-head');
    const badge = element('span', 'kind');
    badge.append(icon(picture));
    const names = element('div', 'names');
    names.append(element('h3', '', title),
      element('p', 'symbology', formatOf(detection)));
    head.append(badge, names);
    if (detections.length > 1) head.append(element('span', 'tag', String(index + 1)));
    card.append(head);
    if (places > 1) card.append(element('p', 'muted', counted(words.places, places)));
    if (!known) {
      card.append(element('p', 'muted', words.noText));
      return card;
    }

    const value = element('pre', 'value', text);
    if (fields.length > 0) {
      const facts = element('dl', 'fields');
      for (const [label, content, key] of fields) {
        const row = element('div');
        const said = element('dd', '', content);
        row.append(element('dt', '', label), said);
        if (key === 'network' || key === 'password') {
          const cell = element('dd', 'cell');
          cell.append(copyButton(content, said, words.copy, key));
          row.append(cell);
        }
        facts.append(row);
      }
      card.append(facts);
    }
    card.append(value);
    if (note) card.append(element('p', 'muted', note));

    const actions = element('div', 'card-actions');
    const address = webAddress(text);
    if (address !== null) {
      // The host is the one the browser goes to, whatever the text looks like.
      const link = element('a', 'button open', filled(words.open, { host: address.host }));
      link.href = address.href;
      link.target = '_blank';
      link.rel = 'noopener noreferrer nofollow';
      link.append(element('span', 'offstage', words.newTab));
      if (address.origin === HOME) {
        const mark = document.querySelector('.brand img').cloneNode(); // the logo of the header
        mark.className = 'mark';
        actions.append(mark);
      }
      actions.append(link);
    }
    actions.append(copyButton(text, value, fields.length > 0 ? words.copyAll : words.copy,
      detections.length > 1 ? 'code' : 'text', index + 1));
    card.append(actions);

    // The score judges the first code, and only some profiles compute one. null is not zero.
    const score = record(report.score);
    if (index === 0 && typeof score.value === 'number') {
      const quality = element('div', 'quality');
      const meter = element('meter');
      Object.assign(meter, { min: 0, max: 100, value: score.value });
      meter.setAttribute('aria-hidden', 'true');
      quality.append(element('span', '', filled(words.quality,
        { value: numbers.format(score.value), grade: words.grades[score.grade] ?? score.grade })), meter);
      card.append(quality);
    }
    pointsTo(card, index + 1);
    return card;
  }

  function showReport(reply, source, profile, orientation, again) {
    const { report } = reply;
    const detections = list(report.detections);
    const whole = isComplete(report);
    const { naturalWidth: width, naturalHeight: height, hidden } = view.image;
    const where = filled(hidden || !width ? words.where : words.whereSized,
      { name: source.name, width: numbers.format(width), height: numbers.format(height), time: duration(reply.ms) });
    view.cards.classList.toggle('again', again);
    if (detections.length === 0) {
      show(whole ? 'empty' : 'inconclusive', whole ? words.none : words.unlisted,
        whole ? where : filled(words.stopped, { name: source.name }), { report, next: nextSteps(source, profile) });
    } else {
      show('result', counted(words.found, detections.length), whole ? where : `${where} ${words.maybeMore}`, {
        report, cards: detections.map((row, index, rows) => renderCard(row, index, rows, report)),
      });
      if (!hidden) {
        drawOutlines(view.outlines, view.tags, view.image, detections, orientation,
          (row) => MATRIX.includes(row.symbology), (code) => filled(words.tag, { code }));
        // What a mark on the picture is, when it is not the edge of the code.
        const marks = [['line', words.line], ['dots', words.dots]];
        for (const shape of view.outlines.querySelectorAll('[data-code]')) {
          pointsTo(shape, Number(shape.dataset.code));
          const head = view.cards.children[Number(shape.dataset.code) - 1].querySelector('.card-head');
          const said = marks.find(([name]) => shape.classList.contains(name))?.[1];
          if (said && !head.nextElementSibling?.classList.contains('line-note')) head.after(element('p', 'muted line-note', said));
        }
        for (const tag of view.tags.children) {
          pointsTo(tag, Number(tag.dataset.code));
          tag.addEventListener('click', () => {
            const card = view.cards.children[Number(tag.dataset.code) - 1];
            card.scrollIntoView({ block: 'nearest', behavior: calm() ? 'auto' : 'smooth' });
            card.focus({ preventScroll: true });
          });
        }
      }
      // A long text scrolls inside its card: the keyboard must reach it.
      for (const value of view.cards.querySelectorAll('.value')) {
        if (value.scrollHeight > value.clientHeight + 1) value.tabIndex = 0;
      }
    }
    view.json.dataset.scan = String(scans);
    view.json.dataset.profile = profile;
  }

  // A loading error, an input the scanner refused and a scanner fault are told apart from each
  // other and from an empty result. Each one says what to do next.
  function showError(reply, source, profile) {
    const error = record(reply.error);
    const { name } = source;
    view.json.dataset.scan = String(scans);
    view.json.dataset.profile = profile;
    if (reply.phase === 'size') {
      show('error', words.tooLarge, filled(words.tooLargeHint, { name }), { error: 'input' });
    } else if (reply.phase === 'read') {
      show('error', source.scene === null ? words.fileUnread : words.pictureUnread,
        source.unread(error), { error: 'input' });
    } else if (reply.phase === 'load') {
      show('error', words.notLoaded, `${words.notLoadedHint} (${error.message})`,
        { error: 'loading', code: error.code });
    } else if (error.qrs) {
      show('error', words.refused, filled(words.refusals[error.qrs] ?? words.refusedOther, { name, message: error.message, code: error.qrs }),
        { error: 'input', code: error.qrs });
    } else {
      show('error', words.fault, filled(words.faultHint, { name, message: error.message }),
        { error: 'fault', code: error.code });
    }
  }

  // Bring the picture and the first card into the window by the shortest way, and only when a part
  // of them is outside.
  function bringIntoView() {
    const margin = 12;
    const { top } = view.stage.getBoundingClientRect();
    const last = view.cards.firstElementChild ?? view.headline;
    const bottom = Math.max(last.getBoundingClientRect().bottom, view.stage.getBoundingClientRect().bottom);
    const room = window.innerHeight;
    if (top >= 0 && bottom <= room) return;
    const fits = bottom - top + 2 * margin <= room;
    window.scrollBy({ top: fits && top >= margin ? bottom - room + margin : top - margin,
      behavior: calm() ? 'auto' : 'smooth' });
  }

  // The page takes the hue of the picture. Only the hue and its strength change: the lightness of
  // each surface is fixed in the style sheet, so the text keeps its contrast.
  function light({ hue, chroma }) {
    root.style.setProperty('--hue', String(hue));
    root.style.setProperty('--chroma', String(chroma));
  }

  // Shows a picture. The promise settles once the browser has drawn it, or has said that it cannot.
  function display(source, address) {
    if (shown === source) return source.displayed;
    shown = source;
    view.image.alt = source.alt;
    view.image.hidden = false;
    view.photo.classList.remove('unseen');
    source.displayed = (async () => {
      if (view.image.src !== address) {
        view.image.removeAttribute('srcset');
        view.image.src = address;
      }
      try {
        await view.image.decode();
      } catch {
        if (shown !== source) return;
        view.image.hidden = true;
        view.photo.classList.add('unseen');
        return;
      }
      if (shown !== source) return;
      const { naturalWidth: width, naturalHeight: height } = view.image;
      view.photo.style.setProperty('--w', String(width));
      view.photo.style.setProperty('--h', String(height));
      if (source.scene === null) light(colourOf(view.image));
    })();
    return source.displayed;
  }

  // Scan what is chosen, with the selected profile. byHand: the visitor just chose it, so the page
  // brings the result into view.
  async function scanChosen(byHand) {
    const source = chosen;
    const profile = view.profile.value;
    const again = shown === source;
    scans += 1;
    const serial = scans;
    for (const button of view.gallery.querySelectorAll('[data-picture]')) {
      button.setAttribute('aria-pressed', String(button.dataset.picture === source.scene));
    }
    say(null);
    // A picture of the gallery is on the page at once, from its own address.
    if (source.scene !== null) display(source, pictureUrl(source.scene, false));
    if (failed) {
      show('error', words.notLoaded, words.notLoadedHint, { error: 'loading' });
      return;
    }
    if (ready === null) show('loading', words.loading, filled(words.waiting, { name: source.name })); // scanned once it has loaded
    else show('scanning', words.scanning, filled(words.searching[profile], { name: source.name }), { keep: again });

    let reply;
    let orientation = 1;
    try {
      const blob = await source.open();
      if (serial !== scans) return;
      if (blob.size > MAX_BYTES) {
        reply = { ok: false, phase: 'size' };
      } else {
        if (source.scene === null && shown !== source) {
          if (previewUrl !== null) URL.revokeObjectURL(previewUrl);
          previewUrl = URL.createObjectURL(blob);
          display(source, previewUrl);
        }
        if (ready === null) return;
        const bytes = await blob.arrayBuffer();
        orientation = orientationOf(bytes);
        reply = await ready.scan(bytes, profile);
      }
    } catch (error) {
      reply = { ok: false, phase: 'read', error: { message: String(error?.message ?? error) } };
    }
    if (serial !== scans) return; // a newer picture or profile replaced this scan
    if (reply.ok) await source.displayed; // the outlines need the size of the image
    if (serial !== scans) return;
    if (reply.ok) showReport(reply, source, profile, orientation, again);
    else showError(reply, source, profile);
    if (byHand) bringIntoView();
  }

  function chooseFile(file, name = file.name) {
    chosen = {
      name, scene: null, alt: filled(words.chosenAlt, { name }), open: async () => file,
      unread: () => filled(words.fileUnreadHint, { name }),
    };
    scanChosen(true);
  }

  function choosePicture(button, byHand) {
    const { picture, name, hue, chroma, sha256 } = button.dataset;
    light({ hue, chroma });
    chosen = {
      name, scene: picture, alt: button.dataset.alt,
      open: () => openPicture(pictureUrl(picture, false), sha256, words),
      unread: (error) => filled(words.pictureUnreadHint, { cause: error.message }),
    };
    scanChosen(byHand);
  }

  // The line under the buttons: its own text, or what just went wrong with a paste.
  function say(text) {
    view.hint.textContent = text ?? view.hint.dataset.text;
    view.hint.toggleAttribute('data-said', text !== null);
  }

  const isImage = (type) => /^image\//.test(type);

  async function pasteImage() {
    try {
      for (const item of await navigator.clipboard.read()) {
        const type = item.types.find(isImage);
        if (type) {
          chooseFile(await item.getType(type), words.pasted);
          return;
        }
      }
      say(words.clipboardEmpty);
    } catch {
      say(words.clipboardRefused);
    }
  }

  // The three profiles on the picture of the page, when the comparison is opened.
  async function compareProfiles() {
    if (!view.compare.open || chosen === null || ready === null || compared === chosen) return;
    const source = chosen;
    compared = source;
    view.compareStatus.dataset.state = 'scanning';
    view.compareStatus.textContent = filled(words.comparing, { name: source.name });
    try {
      const bytes = await (await source.open()).arrayBuffer();
      for (const row of view.compareTable.querySelectorAll('tr[data-profile]')) {
        const reply = await ready.scan(bytes.slice(0), row.dataset.profile);
        if (compared !== source) return;
        const [codes, time] = row.querySelectorAll('td');
        if (!reply.ok) throw new Error(reply.error.message);
        const found = list(reply.report.detections);
        row.dataset.codes = JSON.stringify(found.map((one) => `${one.symbology}:${record(one.content).text}`).sort());
        row.dataset.engine = String(record(reply.report.versions).scanner);
        row.dataset.complete = String(isComplete(reply.report));
        codes.textContent = found.length === 0 ? words.compareNone : found.map(formatOf).join(words.comma);
        time.textContent = duration(reply.ms);
      }
      view.compareStatus.dataset.state = 'done';
      view.compareStatus.textContent = filled(words.compared, { name: source.name });
    } catch (error) {
      compared = null;
      view.compareStatus.dataset.state = 'error';
      view.compareStatus.textContent = filled(words.compareStopped, { message: error.message });
    }
  }

  // The same choice in the three buttons and in the #profile list.
  function selectProfile(profile) {
    view.profile.value = profile;
    view.choices.querySelector(`input[value="${profile}"]`).checked = true;
    view.profileHint.textContent = words.searches[profile];
    if (chosen !== null) scanChosen(false);
  }

  view.hint.dataset.text = view.hint.textContent;
  // Where a page cannot name its pictures in its markup, they get their addresses here.
  const opening = view.gallery.querySelector('[data-picture]').dataset;
  if (!view.image.hasAttribute('src')) view.image.src = pictureUrl(opening.picture, false);
  for (const button of view.gallery.querySelectorAll('[data-picture]')) {
    const small = button.querySelector('img');
    if (!small.hasAttribute('src')) small.src = pictureUrl(button.dataset.picture, true);
    // A small picture that did not load leaves a plain tile above its name.
    small.decode().catch(() => { if (small.complete && small.naturalWidth === 0) small.src = NO_PICTURE; });
    button.addEventListener('click', () => choosePicture(button, true));
  }
  view.file.addEventListener('change', () => {
    const file = view.file.files?.[0];
    if (file) chooseFile(file);
    view.file.value = ''; // the same file can be chosen again
  });
  if (navigator.clipboard?.read) {
    view.paste.hidden = false;
    view.paste.addEventListener('click', pasteImage);
  }
  window.addEventListener('paste', (event) => {
    const file = [...(event.clipboardData?.files ?? [])].find(({ type }) => isImage(type));
    if (!file) return;
    event.preventDefault();
    chooseFile(file, words.pasted);
  });

  // The whole page takes a dropped file, and the picture shows it while the file is over the page.
  let over = 0;
  const holdsFile = (event) => [...(event.dataTransfer?.types ?? [])].includes('Files');
  const settle = () => { over = 0; view.scanner.classList.remove('dragging'); };
  window.addEventListener('dragenter', (event) => {
    if (!holdsFile(event)) return;
    over += 1;
    view.scanner.classList.add('dragging');
  });
  window.addEventListener('dragleave', (event) => {
    if (!holdsFile(event)) return;
    over -= 1;
    if (over <= 0) settle();
  });
  window.addEventListener('dragover', (event) => event.preventDefault());
  window.addEventListener('drop', (event) => {
    event.preventDefault();
    settle();
    const file = event.dataTransfer?.files?.[0];
    if (file) chooseFile(file);
  });

  view.profile.addEventListener('change', () => selectProfile(view.profile.value));
  for (const input of view.choices.querySelectorAll('input')) {
    input.addEventListener('change', () => selectProfile(input.value));
  }
  view.compare.addEventListener('toggle', compareProfiles);
  for (const button of document.querySelectorAll('[data-copy]')) {
    const source = byId(button.dataset.copy);
    button.replaceWith(copyButton(source.textContent, source, words.copy, button.dataset.copy));
  }

  // A picture of the page that is described further down is scanned from there too.
  for (const button of document.querySelectorAll('[data-scan-picture]')) {
    button.addEventListener('click', () => choosePicture(view.gallery.querySelector(`[data-picture="${button.dataset.scanPicture}"]`), true));
  }

  show('loading', words.loading);
  // The first picture of the gallery is the one on the page: it is scanned as soon as the scanner
  // has loaded, unless the visitor was faster or asked the browser to save data.
  engine.then((loaded) => {
    ready = loaded;
    if (chosen !== null) scanChosen(true);
    else if (navigator.connection?.saveData) show('ready', words.ready, words.readyHint);
    else choosePicture(view.gallery.querySelector('[data-picture]'), false);
  }, (error) => {
    failed = true;
    show('error', words.notLoaded, `${words.notLoadedHint} (${error.message})`,
      { error: 'loading', code: error.code });
  });
}
