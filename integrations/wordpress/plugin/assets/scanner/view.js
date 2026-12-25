// The scanner on the page: every scanner of the page, one engine for all of them. The engine runs
// in a module worker so that a long scan never freezes the page, and on the page itself when the
// site serves these files from a place a worker cannot start from.
//
// Each scanner follows the page contract of the engine's distribution/acceptance/README.md,
// with data-qrbs roles in place of element ids so that a page can hold several scanners:
// "file" (the image input), "profile" (fast, frame or full), "result" (data-state and
// data-scan) and "report" (the last report as JSON, with its data-scan and data-profile).
// data-state is idle, loading, scanning, then result, empty, inconclusive or error.
//
// The WordPress plugin and the Joomla module ship this same file; a unit test compares them.
import {
  describeDetections, finalState, format, sniffType, SUPPORTED_TYPES,
} from './results.js';
import { codeShapes, imageFrame, shownSize } from './picture.js';
import { followLook } from './theme.js';

// ------------------------------------------------------------------ the engine

let client = null;

function workerClient(worker) {
  let nextId = 0;
  const replies = new Map();
  worker.onmessage = (event) => {
    const resolve = replies.get(event.data && event.data.id);
    if (resolve) {
      replies.delete(event.data.id);
      resolve(event.data);
    }
  };
  // A worker whose script cannot load answers nothing: every pending request fails.
  worker.onerror = (event) => {
    event.preventDefault();
    for (const [id, resolve] of replies) {
      replies.delete(id);
      resolve({ id, ok: false, phase: 'worker', error: { message: event.message || 'worker error' } });
    }
  };
  const ask = (request, transfer = []) => new Promise((resolve) => {
    nextId += 1;
    replies.set(nextId, resolve);
    worker.postMessage({ ...request, id: nextId }, transfer);
  });
  return {
    load: () => ask({ type: 'load' }),
    scan: (bytes, profile) => {
      const buffer = bytes.slice().buffer;
      return ask({ type: 'scan', bytes: buffer, profile }, [buffer]);
    },
  };
}

async function pageClient() {
  const engine = await import('./engine.js');
  const run = async (phase, work) => {
    try {
      return { ok: true, ...(await work()) };
    } catch (error) {
      return { ok: false, phase, error: engine.describe(error) };
    }
  };
  return {
    load: () => run('load', () => engine.load()),
    scan: (bytes, profile) => run('scan', () => engine.scan(bytes, profile)),
  };
}

/** The engine client, started once per page: { client, loaded } where loaded is the reply. */
function engine() {
  client ??= (async () => {
    let worker = null;
    try {
      worker = new Worker(new URL('./worker.js', import.meta.url), { type: 'module' });
    } catch {
      worker = null; // A worker from another origin than the page is refused: use the page.
    }
    if (worker) {
      const remote = workerClient(worker);
      const loaded = await remote.load();
      // The worker started: its answer stands, success or a failure of the engine itself.
      if (loaded.ok || loaded.phase !== 'worker') return { client: remote, loaded };
      worker.terminate();
    }
    const local = await pageClient();
    return { client: local, loaded: await local.load() };
  })();
  return client;
}

// ------------------------------------------------------------------ one scanner

const SVG = 'http://www.w3.org/2000/svg';
const COPIED_MS = 2000;
// Messages that follow each other faster than this are read out as one: the last.
const SAY_MS = 250;

function element(name, className, role) {
  const node = document.createElement(name);
  node.className = className;
  if (role) node.dataset.qrbs = role;
  return node;
}

function setup(root) {
  const part = (name) => root.querySelector(`[data-qrbs="${name}"]`);
  const texts = JSON.parse(root.dataset.qrbsTexts || '{}');
  const text = (key, ...values) => format(texts[key] ?? key, ...values);
  const fileInput = part('file');
  const cameraInput = part('camera');
  const profileSelect = part('profile');
  const controls = profileSelect.closest('.qrbs__controls') ?? profileSelect;
  const result = part('result');
  const summaryText = part('summary');
  const list = part('detections');
  const report = part('report');
  const drop = part('drop');

  // The row that takes the place of the start area once an image is chosen. It is built here and
  // not in the page's markup: a site that copied the markup of an earlier release has it too.
  const source = element('div', 'qrbs__source', 'source');
  const picture = element('div', 'qrbs__picture', 'picture');
  const preview = element('img', 'qrbs__preview', 'preview');
  preview.alt = text('preview');
  const marks = document.createElementNS(SVG, 'svg');
  marks.setAttribute('class', 'qrbs__marks');
  marks.setAttribute('aria-hidden', 'true');
  marks.setAttribute('focusable', 'false');
  marks.dataset.qrbs = 'marks';
  picture.append(preview, marks);
  picture.hidden = true;
  const about = element('div', 'qrbs__about');
  const privacy = element('p', 'qrbs__privacy');
  privacy.textContent = text('private');
  const again = element('button', 'qrbs__button qrbs__button--quiet qrbs__again', 'again');
  again.type = 'button';
  again.textContent = text('again');
  about.append(summaryText, privacy, again);
  source.append(picture, about);
  result.prepend(source);

  // The one live region of the scanner: what it says, a screen reader reads when it is free.
  const status = element('p', 'qrbs__status', 'status');
  status.setAttribute('role', 'status');
  root.append(status);
  result.removeAttribute('aria-live');
  controls.hidden = true;
  // The report scrolls inside its box: every browser lets the keyboard into it, under its title.
  report.tabIndex = 0;
  report.setAttribute('role', 'region');
  report.setAttribute('aria-label', report.parentElement.querySelector('summary')?.textContent ?? 'JSON');

  let current = null; // { bytes: Uint8Array, name: string, frame: object }
  let read = null; // The report of the current image.
  let scans = 0;
  let saying = 0;

  const say = (message) => {
    clearTimeout(saying);
    status.textContent = '';
    saying = setTimeout(() => { status.textContent = message; }, SAY_MS);
  };

  const setState = (state, message) => {
    result.dataset.state = state;
    summaryText.textContent = message;
    say(message);
  };

  // A part that goes away hands the keyboard to `next`, never back to the top of the page.
  const hide = (node, next) => {
    if (node.contains(document.activeElement)) next.focus();
    node.hidden = true;
  };

  // ---------------------------------------------------------------- the picture

  // An outline around each code, or the line that crossed a barcode with a dot at each end, once
  // both the picture and the report are there. Nothing is drawn when the browser shows another size
  // than the file's header says: it would be in the wrong place.
  const drawMarks = () => {
    marks.replaceChildren();
    if (!read || !current?.frame || picture.hidden) return;
    const { width, height } = shownSize(current.frame);
    if (preview.naturalWidth !== width || preview.naturalHeight !== height) return;
    marks.setAttribute('viewBox', `0 0 ${width} ${height}`);
    const draw = (name, attributes, parent = marks) => {
      const node = document.createElementNS(SVG, name);
      for (const [key, value] of Object.entries(attributes)) node.setAttribute(key, value);
      parent.append(node);
      return node;
    };
    for (const [number, { points }] of codeShapes(read, current.frame).entries()) {
      const path = points.map((point) => point.map((value) => value.toFixed(1)).join(' '));
      if (points.length === 4) {
        for (const kind of ['qrbs__mark-edge', 'qrbs__mark']) draw('path', { class: kind, d: `M${path.join('L')}z` });
        continue;
      }
      const [[x1, y1], [x2, y2]] = points;
      const id = `${fileInput.id}-line-${number}`;
      const gradient = draw('linearGradient', { id, gradientUnits: 'userSpaceOnUse', x1, y1, x2, y2 });
      for (const end of ['from', 'to']) draw('stop', { class: `qrbs__${end}`, offset: end === 'from' ? 0 : 1 }, gradient);
      const group = draw('g', { class: 'qrbs__mark qrbs__mark--line' });
      // A line of no length with round ends is a dot, of the same size on every picture.
      for (const [kind, d] of [['line-edge', `M${path.join('L')}`], ['dot-edge', path.map((at) => `M${at}h0.01`).join('')],
        ['line', `M${path.join('L')}`], ['dot', path.map((at) => `M${at}h0.01`).join('')]]) {
        draw('path', { class: `qrbs__${kind}`, d, ...(kind.endsWith('edge') ? {} : { stroke: `url(#${id})` }) }, group);
      }
    }
  };

  // The chosen image, from the visitor's own memory. A browser that cannot draw it, or a site
  // policy that refuses blob: images, simply shows the results alone.
  const showPicture = (bytes, type) => {
    if (preview.src) URL.revokeObjectURL(preview.src);
    picture.hidden = true;
    preview.removeAttribute('src');
    marks.replaceChildren();
    if (bytes) preview.src = URL.createObjectURL(new Blob([bytes], { type }));
  };
  preview.addEventListener('load', () => {
    picture.style.setProperty('--qrbs-ratio', preview.naturalWidth / preview.naturalHeight);
    picture.hidden = false;
    drawMarks();
  });
  preview.addEventListener('error', () => { picture.hidden = true; });

  // ---------------------------------------------------------------- the codes

  const loadFailure = (reply) => {
    const error = reply.error || {};
    const detail = `${error.message || ''} ${error.cause || ''}`;
    if (/wasm-unsafe-eval|content security policy|\bCSP\b/i.test(detail)) return text('csp');
    return text('loadFailed', error.code || error.message || 'unknown');
  };

  const scanFailure = (reply) => {
    const error = reply.error || {};
    if (error.qrs === 'QRS-001' || error.qrs === 'QRS-002') return text('unreadable');
    return text('scanFailed', error.message || 'unknown');
  };

  function copyButton(value, output) {
    const button = element('button', 'qrbs__button qrbs__copy');
    button.type = 'button';
    button.textContent = text('copy');
    button.setAttribute('aria-describedby', output.id);
    let timer = 0;
    button.addEventListener('click', async () => {
      // The button keeps its width, so that nothing beside it moves.
      button.style.minInlineSize = `${button.offsetWidth}px`;
      let copied = true;
      try {
        await navigator.clipboard.writeText(value);
      } catch {
        // Refused, or a page without https: the text is selected, ready for the visitor to copy.
        copied = false;
        getSelection()?.selectAllChildren(output);
      }
      const message = text(copied ? 'copied' : 'copyFailed');
      button.classList.toggle('qrbs__copy--done', copied);
      button.textContent = message;
      say(message);
      clearTimeout(timer);
      timer = setTimeout(() => {
        button.classList.remove('qrbs__copy--done');
        button.textContent = text('copy');
      }, COPIED_MS);
    });
    return button;
  }

  function note(message) {
    const paragraph = element('p', 'qrbs__note');
    paragraph.textContent = message;
    return paragraph;
  }

  // The site a link opens, for a text that writes it in another way than the browser.
  function openedSite(row) {
    const paragraph = element('p', 'qrbs__note qrbs__opens');
    paragraph.id = `${fileInput.id}-opens-${row.index}`;
    const site = document.createElement('strong');
    site.dir = 'ltr';
    site.textContent = row.opens;
    paragraph.append(`${text('opens')} `, site);
    return paragraph;
  }

  // Decoded text is shown as text only: text nodes, never markup. The site of a link is in bold.
  function decodedText(row) {
    const output = element('p', 'qrbs__text');
    output.id = `${fileInput.id}-code-${row.index}`;
    output.dir = 'auto';
    const [before, site, after] = row.site ?? [];
    if (site) {
      const strong = document.createElement('strong');
      strong.textContent = site;
      output.append(before, strong, after);
    } else {
      output.textContent = row.shown;
    }
    return output;
  }

  function render(scanReport) {
    list.replaceChildren();
    for (const row of describeDetections(scanReport, texts.kinds || {})) {
      const item = element('li', 'qrbs__detection');
      item.dataset.symbology = row.symbology;
      const meta = element('p', 'qrbs__meta');
      meta.textContent = `${row.format} · ${row.kind}`;
      const output = decodedText(row);
      item.append(meta, output);
      if (row.hidden > 0) item.append(note(text('hidden', row.hidden)));
      if (row.lossy) item.append(note(text('lossy')));
      const opened = row.opens && openedSite(row);
      if (opened) item.append(opened);
      if (row.url) item.append(note(text('linkNote')));
      const actions = element('p', 'qrbs__item-actions');
      actions.append(copyButton(row.text, output));
      if (row.url) {
        const open = element('a', 'qrbs__button qrbs__button--quiet qrbs__open');
        open.href = row.url;
        open.target = '_blank';
        open.rel = 'noopener noreferrer nofollow';
        open.textContent = text('openLink');
        open.setAttribute('aria-describedby', opened ? `${output.id} ${opened.id}` : output.id);
        actions.append(open);
      }
      item.append(actions);
      list.append(item);
    }
  }

  // The number of codes in words. The page brings the first twenty, in the plural forms of its
  // own language; a larger number uses a sentence that needs no plural.
  const foundText = (count) => texts.counts?.[count - 1] ?? text('found', count);

  // ---------------------------------------------------------------- a scan

  // A finished scan: its number and profile on the report, then the state. Another reading mode
  // is offered when the image itself was read, whatever came out of it.
  function finish(scan, profile, state, message, { json = '', modes = false } = {}) {
    report.dataset.scan = String(scan);
    report.dataset.profile = profile;
    report.textContent = json;
    if (modes) controls.hidden = false;
    else hide(controls, again);
    setState(state, message);
  }

  async function scanCurrent() {
    if (!current) return;
    const image = current;
    const profile = profileSelect.value;
    scans += 1;
    const scan = scans;
    const forgotten = () => scan !== scans || image !== current;
    result.dataset.scan = String(scan);
    // The previous result goes first: a failed or empty scan never leaves an older code shown.
    list.replaceChildren();
    read = null;
    drawMarks();
    if (!current.bytes) {
      finish(scan, profile, 'error', text(current.problem));
      return;
    }
    setState('loading', text('loading'));
    const { client: scanner, loaded } = await engine();
    if (forgotten()) return;
    if (!loaded.ok) {
      finish(scan, profile, 'error', loadFailure(loaded));
      return;
    }
    root.dataset.qrbsEngineVersion = loaded.version;
    // The mode is there for a site that rewrote this text when it named both.
    setState('scanning', text('scanning', current.name, profile));
    const reply = await scanner.scan(current.bytes, profile);
    if (forgotten()) return;
    if (!reply.ok) {
      finish(scan, profile, 'error', scanFailure(reply));
      return;
    }
    render(reply.report);
    read = reply.report;
    drawMarks();
    const state = finalState(reply.report);
    const message = state === 'result' ? foundText(reply.report.detections.length) : text(state);
    finish(scan, profile, state, message, { json: JSON.stringify(reply.report, null, 2), modes: true });
  }

  async function useFile(file) {
    if (!file) return;
    const bytes = new Uint8Array(await file.arrayBuffer());
    const name = file.name ? `“${file.name}”` : 'image';
    const type = sniffType(bytes);
    if (type) {
      current = { bytes, name, frame: imageFrame(bytes) };
    } else {
      // An image type the engine does not read is refused before any engine work.
      const image = typeof file.type === 'string' && file.type.startsWith('image/')
        && !SUPPORTED_TYPES.includes(file.type);
      current = { bytes: null, name, problem: image ? 'unsupported' : 'unreadable' };
    }
    const scanning = scanCurrent();
    showPicture(type ? bytes : null, type);
    hide(drop, again);
    await scanning;
  }

  // Back to the start area. A scan still running is forgotten, and so is the image.
  function startAgain() {
    current = null;
    read = null;
    report.textContent = '';
    list.replaceChildren();
    showPicture(null);
    controls.hidden = true;
    drop.hidden = false;
    setState('idle', text('idle'));
    fileInput.focus();
  }

  for (const input of [fileInput, cameraInput]) {
    input?.addEventListener('change', () => {
      void useFile(input.files && input.files[0]);
      // The same file chosen twice is read twice.
      input.value = '';
    });
  }
  again.addEventListener('click', startAgain);
  profileSelect.addEventListener('change', () => { void scanCurrent(); });
  // An image can be dropped anywhere on the scanner, before a scan and after one.
  const holdsFiles = (event) => Boolean(event.dataTransfer?.types.includes('Files'));
  root.addEventListener('dragover', (event) => {
    if (!holdsFiles(event)) return;
    event.preventDefault();
    root.classList.add('qrbs--over');
  });
  root.addEventListener('dragleave', (event) => {
    if (!root.contains(event.relatedTarget)) root.classList.remove('qrbs--over');
  });
  root.addEventListener('drop', (event) => {
    root.classList.remove('qrbs--over');
    if (!holdsFiles(event)) return;
    event.preventDefault();
    void useFile(event.dataTransfer.files[0]);
  });
  // The engine (about 2.5 MB) is fetched once a visitor reaches for the scanner, not with the page.
  const warm = () => { void engine(); };
  root.addEventListener('pointerenter', warm, { once: true });
  root.addEventListener('focusin', warm, { once: true });
  followLook(root);
  root.dataset.qrbsReady = 'true';
}

for (const root of document.querySelectorAll('[data-qrbs-root]')) setup(root);
