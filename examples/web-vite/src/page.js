// The page around the scanner: the gallery, the picture with its outlines, one card per code.
//
// It knows nothing of where the engine and the pictures come from. The caller hands it both, so the
// same file runs in the Vite example and, joined to another loader, in the CodePen demo.
//
// Three rules hold everywhere below. Decoded text is written as text, never as markup. A decoded
// address opens only when the visitor presses Open, and only when the whole text is one http or
// https address. A card shows the fields the report states and adds no meaning of its own.
import { clearOutlines, drawOutlines, orientationOf } from './outlines.js';
import { colourOf } from './colour.js';

// The names people know the formats by. A format that is not listed shows the report's own name.
const FORMATS = {
  qr_code: 'QR Code', micro_qr_code: 'Micro QR', rectangular_micro_qr_code: 'rMQR',
  data_matrix: 'Data Matrix', aztec: 'Aztec', pdf417: 'PDF417', maxi_code: 'MaxiCode',
  ean13: 'EAN-13', ean8: 'EAN-8', upc_a: 'UPC-A', upc_e: 'UPC-E', code128: 'Code 128',
  code39: 'Code 39', code93: 'Code 93', codabar: 'Codabar', itf: 'ITF', telepen: 'Telepen',
  data_bar: 'GS1 DataBar', data_bar_limited: 'GS1 DataBar Limited',
  data_bar_expanded: 'GS1 DataBar Expanded',
};
const MATRIX = ['qr_code', 'micro_qr_code', 'rectangular_micro_qr_code', 'data_matrix', 'aztec',
  'pdf417', 'maxi_code'];

// The three profiles of the package, in plain words, from the lightest search to the deepest.
const PROFILES = {
  frame: ['Quick', 'The lightest search, made for camera images.'],
  fast: ['Normal', 'Searches more than Quick and scores the first code.'],
  full: ['Thorough', 'Searches the most and scores the first code.'],
};

// The inputs a visitor can put right, by error code: what is wrong with the file, then what to do.
const REFUSED = {
  'QRS-001': 'is not an image the scanner can read. Choose a PNG, JPEG, WebP or GIF file.',
  'QRS-002': 'is too wide or too high for the scanner. Choose a smaller image.',
  'QRS-003': 'has too many pixels for the scanner. Choose a smaller image.',
};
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

// What a mark on the picture is, when it is not the edge of the code.
const SHAPES = [['line', 'The line on the picture is where the scanner read across the bars.'],
  ['dots', 'The dots on the picture are the points the scanner measured. It could not confirm the edge of this code.']];

function emptyCard() {
  const card = element('li', 'card empty');
  card.setAttribute('aria-hidden', 'true');
  return card;
}

const record = (value) => (value !== null && typeof value === 'object' ? value : {});
const list = (value) => (Array.isArray(value) ? value : []);
const calm = () => window.matchMedia('(prefers-reduced-motion: reduce)').matches;
const duration = (ms) => (ms < 1000 ? `${Math.round(ms)}\u00a0ms` : `${(ms / 1000).toFixed(1)}\u00a0s`);
const plural = (count) => (count === 1 ? '1 code' : `${count} codes`);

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

// The GS1 elements a label carries most often, by their application identifier. A date is the six
// digits of the code, year first: the card does not guess its century.
const ELEMENTS = { 10: 'Batch or lot', 11: 'Made, yymmdd', 15: 'Best before, yymmdd', 17: 'Expires, yymmdd', 21: 'Serial number' };

// What a card says about the content, from the payload the report states and nothing else:
// [icon, title, fields, note], a field being [label, value]. An unknown kind is plain text.
function describeContent(detection) {
  const payload = record(detection.payload);
  const fields = [];
  const field = (label, value) => {
    if ((typeof value === 'string' && value !== '') || typeof value === 'number') {
      fields.push([label, String(value)]);
    }
  };
  switch (payload.kind) {
    case 'url':
      return ['link', 'Web address', fields];
    case 'wifi':
      field('Network', payload.ssid);
      field('Password', payload.password);
      field('Security', payload.security);
      if (payload.hidden === true) field('Hidden network', 'yes');
      return ['wifi', 'Wi-Fi network', fields];
    case 'gs1':
    case 'gs1_digital_link': {
      // A number that a region or a company assigned for its own use is no product number.
      const own = { region: 'one region', company: 'one company' }[payload.restricted_circulation];
      // The digits of a retail barcode are the number: they are not repeated as a field.
      if (!own && !/^\d+$/.test(record(detection.content).text)) field('GTIN', payload.gtin);
      for (const { ai, value } of list(payload.elements).map(record)) {
        if (ai !== '01') field(ELEMENTS[ai] ?? `GS1 (${ai})`, value);
      }
      if (payload.conformant === false) field('Check', list(payload.issues)[0]);
      if (payload.kind === 'gs1_digital_link') return ['link', 'GS1 Digital Link', fields];
      if (own) return ['product', 'Number for internal use', fields, `It is unique inside ${own} only.`];
      return ['product', payload.gtin ? 'Product number' : 'GS1 data', fields];
    }
    case 'me_card':
      field('Name', payload.name);
      field('Phone', payload.tel);
      field('Email', payload.email);
      field('Address', payload.url);
      return ['contact', 'Contact', fields];
    case 'v_card':
      return ['contact', 'Contact', fields];
    case 'v_event':
      return ['date', 'Calendar event', fields];
    case 'email':
      field('To', payload.to);
      field('Subject', payload.subject);
      field('Message', payload.body);
      return ['mail', 'Email', fields];
    case 'sms':
      field('Number', payload.number);
      field('Message', payload.body);
      return ['message', 'Text message', fields];
    case 'tel':
      field('Number', payload.number);
      return ['phone', 'Phone number', fields];
    case 'geo':
      field('Latitude', payload.lat);
      field('Longitude', payload.lon);
      return ['place', 'Location', fields];
    case 'crypto':
      field('Scheme', payload.scheme);
      field('Address', payload.address);
      field('Amount', payload.amount);
      return ['payment', 'Payment address', fields];
    default:
      return ['text', 'Text', fields];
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
async function openPicture(address, sha256) {
  let response;
  let blob;
  try {
    response = await fetch(address);
    blob = await response.blob();
  } catch {
    throw new Error('its address could not be reached');
  }
  if (!response.ok) throw new Error(`the server answered HTTP ${response.status}`);
  if (!blob.type.startsWith('image/')) throw new Error('the server did not send the picture');
  if (globalThis.crypto?.subtle) { // browsers offer it on https and on this computer only
    const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', await blob.arrayBuffer()));
    const found = [...digest].map((byte) => byte.toString(16).padStart(2, '0')).join('');
    if (found !== sha256) throw new Error('the server sent another file in its place');
  }
  return blob;
}

// engine: a promise of { scan(bytes, profile) }, which resolves to { ok: true, report, ms } or
//   { ok: false, phase: 'load' or 'scan', error: { name, message, code, qrs } }.
// pictureUrl(name, small): the address of a picture of the gallery.
export function startPage({ engine, pictureUrl }) {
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
      step(`The ${PROFILES[profile][0].toLowerCase()} search does not try everything.`, 'Run the thorough search', () => selectProfile('full'));
    }
    if (source.scene === null) {
      step('Take the picture closer and straight, without glare, and keep the plain margin around the code.',
        'Choose another image', () => view.file.click());
      const why = element('a', '', 'Why a QR code or a barcode does not scan');
      why.href = GUIDE;
      why.target = '_blank';
      why.rel = 'noopener';
      const row = element('li', '', 'Read the guide, with pictures: ');
      row.append(why, '.');
      steps.append(row);
    }
    const sample = view.gallery.querySelector('[data-picture]');
    if (source.scene !== sample.dataset.picture) {
      step('See what a scan shows on a picture that holds two codes.', `Scan the ${sample.dataset.title} picture`,
        () => choosePicture(sample, true));
    }
    return steps.children.length === 0 ? null : [element('h3', '', 'What to try next'), steps];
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

  function copyButton(text, source, label, what) {
    const button = element('button', 'button copy');
    const words = element('span', '', label);
    let timer = null;
    button.type = 'button';
    button.append(words, element('span', 'offstage', ` ${what}`));
    button.addEventListener('click', async () => {
      let done = true;
      try { await copyText(text); } catch { done = false; }
      if (!done) getSelection().selectAllChildren(source);
      button.dataset.done = String(done);
      words.textContent = done ? 'Copied' : 'Not copied';
      view.notice.textContent = done ? `Copied ${what}.`
        : 'The browser refused the copy. The text is selected: copy it with the keyboard.';
      clearTimeout(timer);
      timer = setTimeout(() => {
        delete button.dataset.done;
        words.textContent = label;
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
    const [picture, title, fields, note] = known ? describeContent(detection) : ['text', 'No text', []];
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
      element('p', 'symbology', FORMATS[detection.symbology] ?? String(detection.symbology)));
    head.append(badge, names);
    if (detections.length > 1) head.append(element('span', 'tag', String(index + 1)));
    card.append(head);
    if (places > 1) card.append(element('p', 'muted', `In ${places} places on the image.`));
    if (!known) {
      card.append(element('p', 'muted', 'This code holds no text.'));
      return card;
    }

    const value = element('pre', 'value', text);
    if (fields.length > 0) {
      const facts = element('dl', 'fields');
      for (const [label, content] of fields) {
        const row = element('div');
        const said = element('dd', '', content);
        row.append(element('dt', '', label), said);
        if (label === 'Network' || label === 'Password') {
          const cell = element('dd', 'cell');
          cell.append(copyButton(content, said, 'Copy', `the ${label.toLowerCase()}`));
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
      const link = element('a', 'button open', `Open ${address.host}`);
      link.href = address.href;
      link.target = '_blank';
      link.rel = 'noopener noreferrer nofollow';
      link.append(element('span', 'offstage', ' in a new tab'));
      if (address.origin === HOME) {
        const mark = document.querySelector('.brand img').cloneNode(); // the logo of the header
        mark.className = 'mark';
        actions.append(mark);
      }
      actions.append(link);
    }
    actions.append(copyButton(text, value, fields.length > 0 ? 'Copy all' : 'Copy',
      detections.length > 1 ? `the text of code ${index + 1}` : 'the text'));
    card.append(actions);

    // The score judges the first code, and only some profiles compute one. null is not zero.
    const score = record(report.score);
    if (index === 0 && typeof score.value === 'number') {
      const quality = element('div', 'quality');
      const meter = element('meter');
      Object.assign(meter, { min: 0, max: 100, value: score.value });
      meter.setAttribute('aria-hidden', 'true');
      quality.append(element('span', '', `Scan quality ${score.value} out of 100, ${score.grade}`), meter);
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
    const size = hidden || !width ? '' : `, ${width}\u00a0×\u00a0${height} pixels`;
    const where = `in ${source.name}${size}, in\u00a0${duration(reply.ms)}.`;
    view.cards.classList.toggle('again', again);
    if (detections.length === 0) {
      show(whole ? 'empty' : 'inconclusive', whole ? 'No code found' : 'No code listed', whole
        ? where
        : `in ${source.name}, but the scan stopped before its end, so the image may still hold one.`,
      { report, next: nextSteps(source, profile) });
    } else {
      show('result', `${plural(detections.length)} found`, `${where}${whole ? '' : ' The image may hold more.'}`, {
        report, cards: detections.map((row, index, rows) => renderCard(row, index, rows, report)),
      });
      if (!hidden) {
        drawOutlines(view.outlines, view.tags, view.image, detections, orientation,
          (row) => MATRIX.includes(row.symbology));
        for (const shape of view.outlines.querySelectorAll('[data-code]')) {
          pointsTo(shape, Number(shape.dataset.code));
          const head = view.cards.children[Number(shape.dataset.code) - 1].querySelector('.card-head');
          const said = SHAPES.find(([name]) => shape.classList.contains(name))?.[1];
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
      show('error', 'This image is too large', `${name} is larger than 32 MiB. Choose a smaller image.`, { error: 'input' });
    } else if (reply.phase === 'read') {
      show('error', source.scene === null ? 'The file could not be read' : 'The picture did not load',
        source.unread(error), { error: 'input' });
    } else if (reply.phase === 'load') {
      show('error', 'The scanner did not load', `Nothing was scanned. Reload the page to try again. (${error.message})`,
        { error: 'loading', code: error.code });
    } else if (error.qrs) {
      show('error', 'This file cannot be scanned', `${name} ${REFUSED[error.qrs] ?? `was refused: ${error.message}`} (${error.qrs})`,
        { error: 'input', code: error.qrs });
    } else {
      show('error', 'The scanner stopped', `It stopped while scanning ${name}. Reload the page before scanning again. (${error.message})`,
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
      if (view.image.getAttribute('src') !== address) {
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
      show('error', 'The scanner did not load', 'Nothing was scanned. Reload the page to try again.', { error: 'loading' });
      return;
    }
    if (ready === null) show('loading', 'Loading the scanner…', `Next: ${source.name}.`); // scanned once it has loaded
    else show('scanning', 'Scanning…', `${source.name}, ${PROFILES[profile][0].toLowerCase()} search.`, { keep: again });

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
      name, scene: null, alt: `The chosen image, ${name}`, open: async () => file,
      unread: () => `${name} could not be read. Choose it again.`,
    };
    scanChosen(true);
  }

  function choosePicture(button, byHand) {
    const { picture, title, hue, chroma, sha256 } = button.dataset;
    light({ hue, chroma });
    chosen = {
      name: `the ${title} picture`, scene: picture, alt: button.dataset.alt,
      open: () => openPicture(pictureUrl(picture, false), sha256),
      unread: (error) => `Nothing was scanned, because ${error.message}. Reload the page to try again, or choose an image of your own.`,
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
          chooseFile(await item.getType(type), 'the pasted image');
          return;
        }
      }
      say('The clipboard holds no image. Copy one, then paste it here.');
    } catch {
      say('The browser did not hand over the clipboard. Press Ctrl+V, or ⌘V on a Mac.');
    }
  }

  // The three profiles on the picture of the page, when the comparison is opened.
  async function compareProfiles() {
    if (!view.compare.open || chosen === null || ready === null || compared === chosen) return;
    const source = chosen;
    compared = source;
    view.compareStatus.dataset.state = 'scanning';
    view.compareStatus.textContent = `Scanning ${source.name} with each search…`;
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
        codes.textContent = found.length === 0 ? 'none'
          : found.map((one) => FORMATS[one.symbology] ?? String(one.symbology)).join(', ');
        time.textContent = duration(reply.ms);
      }
      view.compareStatus.dataset.state = 'done';
      view.compareStatus.textContent = `The codes read in ${source.name}, and the time each scan took on this device.`;
    } catch (error) {
      compared = null;
      view.compareStatus.dataset.state = 'error';
      view.compareStatus.textContent = `The comparison stopped: ${error.message}`;
    }
  }

  // The same choice in the three buttons and in the #profile list.
  function selectProfile(profile) {
    view.profile.value = profile;
    view.choices.querySelector(`input[value="${profile}"]`).checked = true;
    view.profileHint.textContent = PROFILES[profile][1];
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
    chooseFile(file, 'the pasted image');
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
    button.replaceWith(copyButton(source.textContent, source, 'Copy', button.dataset.what));
  }

  show('loading', 'Loading the scanner…');
  // The first picture of the gallery is the one on the page: it is scanned as soon as the scanner
  // has loaded, unless the visitor was faster or asked the browser to save data.
  engine.then((loaded) => {
    ready = loaded;
    if (chosen !== null) scanChosen(true);
    else if (navigator.connection?.saveData) show('ready', 'Ready to scan', 'Press a picture, or choose one of yours.');
    else choosePicture(view.gallery.querySelector('[data-picture]'), false);
  }, (error) => {
    failed = true;
    show('error', 'The scanner did not load', `Nothing was scanned. Reload the page to try again. (${error.message})`,
      { error: 'loading', code: error.code });
  });
}
