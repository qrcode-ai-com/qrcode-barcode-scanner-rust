// The page script. It hands the bytes of the chosen image to one module worker and writes what
// comes back as text. It never builds markup from a decoded value and never opens a decoded link.
import { name as packageName, version as packageVersion }
  from '@qrcode-ai-com/qrcode-barcode-scanner-wasm/package.json';
import { wasm } from '@qrcode-ai-com/qrcode-barcode-scanner-wasm/build-info.json';
import { clearOutlines, drawOutlines, orientationOf } from './outlines.js';
import './style.css';

const byId = (id) => document.getElementById(id);
const view = {
  file: byId('file'), dropZone: byId('drop-zone'), profile: byId('profile'),
  previewImage: byId('preview-image'), previewCaption: byId('preview-caption'),
  outlines: byId('outlines'), result: byId('result'), summary: byId('summary'),
  score: byId('score'), timing: byId('timing'), detections: byId('detections'),
  reportDetails: byId('report-details'), reportJson: byId('report-json'),
};

// The names people know the formats by. A format that is not listed shows the report's own name.
const FORMATS = {
  qr_code: 'QR Code', micro_qr_code: 'Micro QR', rectangular_micro_qr_code: 'rMQR',
  data_matrix: 'Data Matrix', aztec: 'Aztec', pdf417: 'PDF417', maxi_code: 'MaxiCode',
  ean13: 'EAN-13', ean8: 'EAN-8', upc_a: 'UPC-A', upc_e: 'UPC-E', code128: 'Code 128',
  code39: 'Code 39', code93: 'Code 93', codabar: 'Codabar', itf: 'ITF', telepen: 'Telepen',
  data_bar: 'GS1 DataBar', data_bar_limited: 'GS1 DataBar Limited',
  data_bar_expanded: 'GS1 DataBar Expanded',
};

const worker = new Worker(new URL('./scanner.worker.js', import.meta.url), { type: 'module' });
const pending = new Map(); // request id -> resolve
let lastRequest = 0;
let scans = 0; // scans started; a reply is shown only while its scan is the latest
let chosen = null; // the latest image, as a File
let previewUrl = null;

worker.onmessage = ({ data }) => {
  const resolve = pending.get(data.id);
  pending.delete(data.id);
  if (resolve) resolve(data);
};
// The worker script itself did not load or run.
worker.onerror = (event) => {
  event.preventDefault();
  const reply = { ok: false, phase: 'load', error: { name: 'WorkerError', code: 'worker_failed',
    message: event.message || 'The scanner worker did not start.', qrs: null } };
  for (const resolve of pending.values()) resolve(reply);
  pending.clear();
};

function request(message, transfer = []) {
  lastRequest += 1;
  const id = lastRequest;
  return new Promise((resolve) => {
    pending.set(id, resolve);
    worker.postMessage({ id, ...message }, transfer);
  });
}

function element(tag, text, className) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  node.textContent = text;
  return node;
}

// One place writes the result region: its state, the summary, the list and the full report.
function show(state, summary, { items = [], score = null, ms = null, report = null } = {}) {
  view.result.dataset.state = state;
  view.result.dataset.scan = String(scans);
  view.summary.textContent = summary;
  view.score.hidden = score === null;
  view.score.textContent = score ?? '';
  view.timing.hidden = ms === null;
  view.timing.textContent = ms === null ? '' : `Scanned in ${Math.round(ms)} ms on this device.`;
  view.detections.replaceChildren(...items);
  view.reportDetails.hidden = report === null;
  view.reportJson.textContent = report === null ? '' : JSON.stringify(report, null, 2);
  view.reportJson.dataset.scan = String(scans);
  view.reportJson.dataset.profile = view.profile.value;
}

// What a report proves: an absent flag is unknown, never false. The list is complete when the
// time budget cut nothing and no capacity left a read or a content out. Only then does an empty
// list prove that the image holds no code this profile can read.
function isComplete(report) {
  const trace = report.trace ?? {};
  const saturation = trace.saturation ?? {};
  return trace.budget_exhausted === false && saturation.reads === false
    && saturation.detections === false;
}

function renderDetection(detection, countsExact) {
  const item = document.createElement('li');
  const symbology = String(detection.symbology);
  const facts = [];
  // What the text is, when the scanner recognised more than plain text: a link, a Wi-Fi network…
  if (detection.payload && detection.payload.kind !== 'text') facts.push(detection.payload.kind);
  if (Array.isArray(detection.occurrences) && detection.occurrences.length !== 1) {
    const copies = detection.occurrences.length;
    facts.push(countsExact ? `${copies} copies` : `at least ${copies} copies`);
  }
  const format = element('p', FORMATS[symbology] ?? symbology, 'format');
  format.append(' ', element('span', facts.join(', '), 'muted'));
  item.append(format, element('pre', detection.content?.text ?? '', 'value'));
  return item;
}

function showReport(report, name, ms) {
  const detections = Array.isArray(report.detections) ? report.detections : [];
  const complete = isComplete(report);
  const countsExact = complete && report.trace.saturation.occurrences === false;
  const options = { ms, report };
  if (detections.length === 0) {
    if (complete) {
      show('empty', `No code found in ${name}. The scan finished: an image without a readable ` +
        'code is a valid result, not an error. If you can see a code in it, try a sharper or ' +
        'closer picture.', options);
    } else {
      show('inconclusive', `No code listed for ${name}, but the scan stopped before its end, so ` +
        'the image may still hold one.', options);
    }
    return;
  }
  const count = detections.length === 1 ? '1 code' : `${detections.length} codes`;
  const list = complete ? '' : ' The image may hold more.';
  // The score judges the first code, and only some profiles compute one. null is not zero.
  const score = report.score
    ? `How well the first code scans: ${report.score.value} out of 100 (${report.score.grade}).`
    : null;
  show('result', `${count} found in ${name}.${list}`, {
    ...options, score, items: detections.map((row) => renderDetection(row, countsExact)),
  });
}

// The inputs a visitor can put right, by error code: what is wrong with the file, then what to do.
const REFUSED = {
  'QRS-001': 'is not an image the scanner can read. Choose a PNG, JPEG, WebP or GIF file.',
  'QRS-002': 'is too wide or too high for the scanner. Choose a smaller image.',
  'QRS-003': 'has too many pixels for the scanner. Choose a smaller image.',
};

// A loading error, an input the scanner refused and a scanner fault are told apart from each
// other and from an empty result. Each one says what to do next.
function showError(reply, name) {
  const { error = {}, phase } = reply;
  if (phase === 'load') {
    show('error', `Loading error (${error.code ?? 'unknown'}): the scanner did not load, so ` +
      `nothing was scanned. Reload the page to try again. ${error.message}`);
  } else if (error.qrs) {
    show('error', `Input error (${error.qrs}): ${name} ` +
      (REFUSED[error.qrs] ?? `was refused by the scanner. ${error.message}`));
  } else {
    show('error', `Scanner fault (${error.name}): the scanner stopped while scanning ${name}. ` +
      `Reload the page before scanning again. ${error.message}`);
  }
}

async function scan(file) {
  chosen = file;
  scans += 1;
  const serial = scans;
  const profile = view.profile.value;
  show('scanning', `Scanning ${file.name}…`);
  clearOutlines(view.outlines);
  const bytes = await file.arrayBuffer();
  const orientation = orientationOf(bytes);
  const reply = await request({ type: 'scan', bytes, profile }, [bytes]);
  if (serial !== scans) return; // a newer image or profile replaced this scan
  if (reply.ok) {
    showReport(reply.report, file.name, reply.ms);
    // The outlines need the size of the image. A file the browser cannot display gets none.
    await view.previewImage.decode().catch(() => {});
    if (serial === scans && !view.previewImage.hidden) {
      drawOutlines(view.outlines, view.previewImage, reply.report.detections ?? [], orientation);
    }
  } else {
    showError(reply, file.name);
  }
  // On a phone the result sits under the image: bring it into view.
  view.result.scrollIntoView({ block: 'nearest' });
}

function choose(file) {
  if (previewUrl !== null) URL.revokeObjectURL(previewUrl);
  previewUrl = URL.createObjectURL(file);
  view.previewImage.hidden = false;
  view.previewImage.alt = `The chosen image, ${file.name}`;
  view.previewImage.removeAttribute('width');
  view.previewImage.removeAttribute('height');
  view.previewImage.src = previewUrl;
  view.previewCaption.textContent = file.name;
  scan(file);
}

// The three sample inputs: an image with two codes, an image with none, and bytes that are not
// an image. Each shows a different outcome.
const samples = {
  async mixed() {
    const response = await fetch(`${import.meta.env.BASE_URL}samples/mixed-code128-qr.png`);
    if (!response.ok) throw new Error(`HTTP ${response.status} for the sample image`);
    return new File([await response.blob()], 'mixed-code128-qr.png', { type: 'image/png' });
  },
  async blank() {
    const canvas = document.createElement('canvas');
    canvas.width = 320;
    canvas.height = 200;
    const context = canvas.getContext('2d');
    context.fillStyle = '#ffffff';
    context.fillRect(0, 0, canvas.width, canvas.height);
    const blob = await new Promise((resolve) => { canvas.toBlob(resolve, 'image/png'); });
    return new File([blob], 'blank.png', { type: 'image/png' });
  },
  async invalid() {
    return new File(['not an image'], 'not-an-image.txt', { type: 'text/plain' });
  },
};

for (const button of document.querySelectorAll('[data-sample]')) {
  button.addEventListener('click', async () => {
    try {
      choose(await samples[button.dataset.sample]());
    } catch (error) {
      scans += 1;
      show('error', `The sample did not load (${error.message}). Reload the page, or choose ` +
        'your own image.');
    }
  });
}
view.file.addEventListener('change', () => {
  const file = view.file.files?.[0];
  if (file) choose(file);
});
view.profile.addEventListener('change', () => {
  if (chosen !== null) scan(chosen);
});
view.previewImage.addEventListener('error', () => {
  view.previewImage.hidden = true;
  view.previewCaption.textContent += ': this browser cannot display it';
});
// A file dropped outside the box would make the browser open it in place of this page.
window.addEventListener('dragover', (event) => event.preventDefault());
window.addEventListener('drop', (event) => event.preventDefault());
view.dropZone.addEventListener('dragover', () => view.dropZone.classList.add('dragging'));
view.dropZone.addEventListener('dragleave', () => view.dropZone.classList.remove('dragging'));
view.dropZone.addEventListener('drop', (event) => {
  view.dropZone.classList.remove('dragging');
  const file = event.dataTransfer?.files?.[0];
  if (file) choose(file);
});

byId('package-name').textContent = packageName;
byId('package-version').textContent = packageVersion;
byId('wasm-sha256').textContent = wasm.sha256;

const loaded = await request({ type: 'load' });
if (loaded.ok) {
  byId('engine-version').textContent = String(loaded.version);
  // A scan started while the scanner was loading reports for itself.
  if (scans === 0) show('ready', 'Ready. Scan the sample, or choose your image.');
} else if (scans === 0) {
  showError(loaded, 'the image');
}
