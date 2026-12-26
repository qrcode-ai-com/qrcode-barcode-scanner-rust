// QR Code & Barcode Scanner, browser image demo for CodePen. MIT License.
//
// This file is glue only. The scanner engine is the published npm package
// @qrcode-ai-com/qrcode-barcode-scanner-wasm 0.15.0, loaded from jsDelivr at that exact version
// and licensed MIT AND Apache-2.0 AND ISC, with the GS1 NOTICE (source: tag v0.15.0 of
// https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust). Nothing of the engine is copied
// here. The page fetches the WebAssembly module itself, refuses it unless its SHA-256 is the
// pinned one, and hands those verified bytes to the package's own loader, in a module worker
// made from a Blob (a page cannot start a worker from another origin's URL). When a sandbox
// refuses that worker, the same loader runs on the page. Images are read in the browser and
// never uploaded. Decoded text is written as text; a web address found in a code opens only when
// the visitor presses its Open link.
//
// It is a classic script with no import statement, so it runs the same whether a host includes
// it as a classic or a module script, and only once if it is included twice.
//
// In the repository, script.js is assembled by examples/build-demos.py: examples/codepen/src/engine.js
// around the page that the Vite example examples/web-vite runs too.
(function () {
  'use strict';
  if (window.qrscanCodepenDemo) return;
  window.qrscanCodepenDemo = true;

  const PACKAGE_URL = 'https://cdn.jsdelivr.net/npm/@qrcode-ai-com/qrcode-barcode-scanner-wasm@0.15.0/';
  const LOADER_URL = `${PACKAGE_URL}auto.js`;
  // wasm.sha256 of the package's build-info.json at 0.15.0.
  const WASM_SHA256 = '6f25b0df95f64f842737af38de55e2db6057e6bada4d9eea2695c200cb30d33d';
  // The pictures of the gallery, on the site of this project, which lets a page on another site read
  // them. The folder carries its date and its files never change. index.html holds the SHA-256 of
  // each picture, and the page scans no other bytes.
  const PICTURES_URL =
    'https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/scenes/2026-12-22/';
  // 0: no time budget, so a scan always runs to its end and a report is never cut short.
  const BUDGET_MS = 0;
  const WORKER_START_MS = 60000;

  // The worker: the package's loader, given the verified bytes, and one scan at a time.
  const WORKER_SOURCE = [
    "import { createScannerLoader } from '" + LOADER_URL + "';",
    'let load = null;',
    'const QRS = /\\[(QRS-\\d{3})\\]/;',
    'function describe(error) {',
    "  const object = error !== null && typeof error === 'object';",
    '  const message = object && error.message !== undefined ? String(error.message) : String(error);',
    '  const qrs = QRS.exec(message);',
    "  return { name: object && error.name ? String(error.name) : 'Error', message,",
    "    code: object && typeof error.code === 'string' ? error.code : null, qrs: qrs ? qrs[1] : null };",
    '}',
    'self.onmessage = async (event) => {',
    '  const message = event.data || {};',
    '  const id = message.id;',
    '  try {',
    "    if (message.type === 'load') {",
    "      const url = URL.createObjectURL(new Blob([message.wasm], { type: 'application/wasm' }));",
    '      load = createScannerLoader({ wasmUrl: url });',
    '      const scanner = await load();',
    '      self.postMessage({ id, ok: true, version: scanner.version(), variant: scanner.variant });',
    '      return;',
    '    }',
    "    if (message.type !== 'scan_image' || load === null) throw new TypeError('unexpected request');",
    '    const scanner = await load();',
    '    const started = performance.now();',
    '    const report = scanner.scan_image(new Uint8Array(message.bytes), message.profile, undefined,',
    '      undefined, message.budgetMs);',
    '    self.postMessage({ id, ok: true, report, ms: performance.now() - started });',
    '  } catch (error) {',
    "    self.postMessage({ id, ok: false, phase: message.type === 'load' ? 'load' : 'scan',",
    '      error: describe(error) });',
    '  }',
    '};',
  ].join('\n');

  async function fetchBytes(url) {
    const response = await fetch(url);
    if (!response.ok) throw new Error(`HTTP ${response.status} for ${url}`);
    return response.arrayBuffer();
  }

  function describe(error) {
    const message = String(error?.message ?? error);
    const qrs = /\[(QRS-\d{3})\]/.exec(message);
    return { name: String(error?.name ?? 'Error'), message,
      code: typeof error?.code === 'string' ? error.code : null, qrs: qrs ? qrs[1] : null };
  }

  // The package's loader in a module worker, given the verified module bytes.
  function workerEngine(wasm) {
    return new Promise((resolve, reject) => {
      const address = URL.createObjectURL(new Blob([WORKER_SOURCE], { type: 'text/javascript' }));
      const worker = new Worker(address, { type: 'module' });
      const pending = new Map(); // request id -> what waits for its reply
      let last = 0;
      let started = false;
      const refuse = (message) => {
        clearTimeout(timer);
        worker.terminate();
        reject(new Error(message));
      };
      const timer = setTimeout(() => refuse('the scanner worker did not answer'), WORKER_START_MS);
      const request = (message, transfer) => new Promise((done) => {
        last += 1;
        pending.set(last, done);
        worker.postMessage({ id: last, ...message }, transfer);
      });
      worker.onmessage = ({ data }) => {
        pending.get(data?.id)?.(data);
        pending.delete(data?.id);
      };
      worker.onerror = (event) => {
        event.preventDefault();
        const message = event.message || 'the scanner worker stopped';
        if (!started) { refuse(message); return; }
        for (const done of pending.values()) done({ ok: false, phase: 'scan', error: describe(new Error(message)) });
        pending.clear();
      };
      const copy = wasm.slice(0);
      request({ type: 'load', wasm: copy }, [copy]).then((reply) => {
        if (!reply.ok) { refuse(reply.error.message); return; }
        started = true;
        clearTimeout(timer);
        resolve({
          runtime: 'a module worker',
          version: String(reply.version),
          scan: (bytes, profile) => request({ type: 'scan_image', bytes, profile, budgetMs: BUDGET_MS }, [bytes]),
        });
      });
    });
  }

  // The same loader on the page, for a sandbox that refuses a Blob module worker.
  async function pageEngine(wasm) {
    const { createScannerLoader } = await import(LOADER_URL);
    const wasmUrl = URL.createObjectURL(new Blob([wasm], { type: 'application/wasm' }));
    const scanner = await createScannerLoader({ wasmUrl })();
    return {
      runtime: 'the page (no worker)',
      version: String(scanner.version()),
      async scan(bytes, profile) {
        await new Promise((painted) => { setTimeout(painted, 30); }); // the scan holds the page: show it first
        const started = performance.now();
        try {
          const report = scanner.scan_image(new Uint8Array(bytes), profile, undefined, undefined, BUDGET_MS);
          return { ok: true, report, ms: performance.now() - started };
        } catch (error) {
          return { ok: false, phase: 'scan', error: describe(error) };
        }
      },
    };
  }

  const write = (id, text) => { document.getElementById(id).textContent = text; };

  async function loadEngine() {
    try {
      const wasm = await fetchBytes(`${PACKAGE_URL}qrcode-barcode-scanner_bg.wasm`);
      const digest = [...new Uint8Array(await crypto.subtle.digest('SHA-256', wasm))]
        .map((byte) => byte.toString(16).padStart(2, '0')).join('');
      write('wasm-sha256', digest);
      if (digest !== WASM_SHA256) throw new Error(`the module has SHA-256 ${digest}, not the pinned one`);
      const loaded = await workerEngine(wasm).catch(() => pageEngine(wasm));
      write('engine-version', loaded.version);
      write('runtime', loaded.runtime);
      return loaded;
    } catch (error) {
      write('engine-version', 'not loaded');
      throw error;
    }
  }

  async function showPackage() {
    try {
      const { name, version } = JSON.parse(new TextDecoder().decode(await fetchBytes(`${PACKAGE_URL}package.json`)));
      write('package-name', String(name));
      write('package-version', String(version));
    } catch (error) {
      write('package-name', `unavailable (${error.message})`);
      write('package-version', 'unavailable');
    }
  }

// Draws where the scanner measured each code, over the displayed image.
//
// The report counts pixels in the stored image. A browser turns a phone photo the way its EXIF tag
// says before it shows it, so each point is turned the same way first.

const SVG = 'http://www.w3.org/2000/svg';

// The EXIF orientation of a JPEG, 1 to 8. 1, as stored, for every other file.
function orientationOf(buffer) {
  const view = new DataView(buffer);
  if (view.byteLength < 4 || view.getUint16(0) !== 0xffd8) return 1;
  let at = 2;
  while (at + 4 <= view.byteLength) {
    const marker = view.getUint16(at);
    if (marker < 0xff01 || marker === 0xffda) return 1;
    const size = view.getUint16(at + 2);
    if (marker === 0xffe1 && at + 18 <= view.byteLength && view.getUint32(at + 4) === 0x45786966) {
      const tiff = at + 10;
      const little = view.getUint16(tiff) === 0x4949;
      const entries = tiff + view.getUint32(tiff + 4, little);
      if (entries + 2 > view.byteLength) return 1;
      const count = view.getUint16(entries, little);
      for (let index = 0; index < count; index += 1) {
        const entry = entries + 2 + index * 12;
        if (entry + 10 > view.byteLength) return 1;
        if (view.getUint16(entry, little) === 0x0112) {
          const value = view.getUint16(entry + 8, little);
          return value >= 1 && value <= 8 ? value : 1;
        }
      }
      return 1;
    }
    at += 2 + size;
  }
  return 1;
}

// A point of the stored image, in the displayed one. width and height are the displayed size.
function turned({ x, y }, orientation, width, height) {
  switch (orientation) {
    case 2: return [width - x, y];
    case 3: return [width - x, height - y];
    case 4: return [x, height - y];
    case 5: return [y, x];
    case 6: return [width - y, x];
    case 7: return [width - y, height - x];
    case 8: return [y, height - x];
    default: return [x, y];
  }
}

const sizes = new WeakMap(); // layer -> what keeps its line widths

function node(tag, attributes) {
  const made = document.createElementNS(SVG, tag);
  for (const [name, value] of Object.entries(attributes)) made.setAttribute(name, value);
  return made;
}

function clearOutlines(svg, tags) {
  sizes.get(svg)?.disconnect();
  svg.replaceChildren();
  tags.replaceChildren();
}

// The frame around the bars of a barcode, as four points of the displayed image, or null.
//
// For a barcode the report gives one line, where the scanner read across the bars, and not how high
// they are. The picture says the rest: this walks away from the line on both sides for as long as
// the same bars are still there, once near each end because a label is seldom level, and past both
// ends for as long as a bar comes before the empty margin.
function frameOfBars(image, [start, end], width, height) {
  const length = Math.hypot(end[0] - start[0], end[1] - start[1]);
  if (length < 24) return null;
  const along = [(end[0] - start[0]) / length, (end[1] - start[1]) / length];
  const across = [-along[1], along[0]];
  const point = (at, away) => [0, 1].map((axis) => start[axis] + along[axis] * at + across[axis] * away);
  const spare = length * 0.15; // how far past an end a bar may be
  const beyond = length * 0.35; // and how far the empty margin after it is looked for
  const reach = length * 1.2; // how far from the line the bars may go

  // The part of the image around the line, as light and dark.
  const around = [-beyond, length + beyond].flatMap((at) => [-reach, reach].map((away) => point(at, away)));
  const [left, right] = [Math.min, Math.max].map((pick) => pick(...around.map(([x]) => x)));
  const [top, bottom] = [Math.min, Math.max].map((pick) => pick(...around.map(([, y]) => y)));
  const box = [Math.max(0, Math.floor(left)), Math.max(0, Math.floor(top)),
    Math.min(width, Math.ceil(right)), Math.min(height, Math.ceil(bottom))];
  const scale = Math.min(1, 900 / length);
  const canvas = document.createElement('canvas');
  canvas.width = Math.max(1, Math.round((box[2] - box[0]) * scale));
  canvas.height = Math.max(1, Math.round((box[3] - box[1]) * scale));
  const context = canvas.getContext('2d', { willReadFrequently: true });
  let data;
  try {
    context.drawImage(image, box[0], box[1], box[2] - box[0], box[3] - box[1], 0, 0, canvas.width, canvas.height);
    ({ data } = context.getImageData(0, 0, canvas.width, canvas.height));
  } catch {
    return null; // a picture the page may show and not read
  }
  const light = ([x, y]) => {
    const [column, row] = [Math.floor((x - box[0]) * scale), Math.floor((y - box[1]) * scale)];
    if (column < 0 || row < 0 || column >= canvas.width || row >= canvas.height) return NaN;
    const at = (row * canvas.width + column) * 4;
    return 0.299 * data[at] + 0.587 * data[at + 1] + 0.114 * data[at + 2];
  };

  const count = Math.max(24, Math.round(length * scale));
  const step = length / count;
  const line = Float64Array.from({ length: count }, (_, index) => light(point((index + 0.5) * step, 0)));
  // How alike the bars of the line and those at this distance are, moved by shift, over the samples
  // first to last: 1 for the same bars, about 0 for anything else.
  const likeness = (away, shift, first, last) => {
    let [n, x, y, xx, yy, xy] = [0, 0, 0, 0, 0, 0];
    for (let index = first; index < last; index += 1) {
      const [one, other] = [line[index], light(point((index + 0.5 + shift) * step, away))];
      if (Number.isNaN(one) || Number.isNaN(other)) continue;
      n += 1; x += one; y += other; xx += one * one; yy += other * other; xy += one * other;
    }
    if (n < (last - first) * 0.9) return 0;
    const spread = Math.sqrt((n * xx - x * x) * (n * yy - y * y));
    return spread > 0 ? (n * xy - x * y) / spread : 0;
  };
  const stride = Math.max(1 / scale, length / 300);
  // How far the bars go on one side, and how much they lean on the way.
  const walk = (side, first, last) => {
    let [reached, moved, missed] = [0, 0, 0];
    for (let away = stride; away <= reach && missed <= 3; away += stride) {
      const [best, shift] = [-2, -1, 0, 1, 2]
        .map((move) => [likeness(side * away, moved + move, first, last), moved + move])
        .reduce((one, other) => (other[0] > one[0] ? other : one));
      if (best > 0.7) [reached, moved, missed] = [away, shift, 0];
      else missed += 1;
    }
    return { away: side * reached, lean: reached === 0 ? 0 : (moved * step) / (side * reached) };
  };
  const part = Math.round(count * 0.3);
  const [first, last] = [[0, part], [count - part, count]].map((ends) => [walk(-1, ...ends), walk(1, ...ends)]);
  if ([first, last].some(([above, below]) => below.away - above.away < length * 0.04)) return null;

  // Past each end: the margin starts where no bar comes for six times the thinnest one. Inside a
  // barcode no gap is wider than four.
  const middle = (Math.min(...line) + Math.max(...line)) / 2;
  const runs = [];
  line.forEach((value, index) => {
    if (index > 0 && (value < middle) === (line[index - 1] < middle)) runs[runs.length - 1] += 1;
    else runs.push(1);
  });
  const thin = [...runs].sort((one, other) => one - other)[Math.floor(runs.length / 5)];
  const past = (from, side) => {
    let last = 0;
    for (let out = 1; out * step <= beyond; out += 1) {
      if (light(point(from + side * out * step, 0)) < middle) {
        if (out * step > spare) return 0;
        last = out;
      } else if (out - last > 6 * thin) {
        return last * step;
      }
    }
    return 0; // no margin was met: the line alone is known
  };
  const margin = Math.max(length * 0.008, 1);
  // Both edges are straight: they pass through what was measured near each end.
  const corner = (at, side, { lean }) => {
    const share = (at / length - 0.15) / 0.7;
    const away = first[side].away + (last[side].away - first[side].away) * share + (side === 0 ? -margin : margin);
    return point(at + lean * away, away);
  };
  const from = -past(0, -1) - margin;
  const to = length + past(length, 1) + margin;
  return [corner(from, 0, first[0]), corner(to, 0, last[0]), corner(to, 1, last[1]), corner(from, 1, first[1])];
}

// Each place the scanner measured: four corners for a 2D code. For a barcode, the frame around the
// bars it crossed, or the line alone when the picture does not show where they end.
// A code without a measured place has a card and no outline. tags is the layer of the numbers, one
// button per place, shown when there are several codes, and nameOf(code) is what a screen reader says
// of it.
function drawOutlines(svg, tags, image, detections, orientation, isMatrix, nameOf) {
  const { naturalWidth: width, naturalHeight: height } = image;
  clearOutlines(svg, tags);
  if (!width || !height) return;
  svg.setAttribute('viewBox', `0 0 ${width} ${height}`);
  // One pixel of the page, in pixels of the image: the lines keep their width at every size.
  const measure = () => svg.style.setProperty('--px', String(width / (svg.getBoundingClientRect().width || width)));
  const observer = new ResizeObserver(measure);
  observer.observe(svg);
  sizes.set(svg, observer);
  measure();

  const prism = node('linearGradient', { id: 'prism', x1: 0, y1: 1, x2: 1, y2: 0 });
  for (const [offset, name] of [[0, 'violet'], [0.5, 'blue'], [1, 'turquoise']]) {
    prism.append(node('stop', { offset, class: name }));
  }
  svg.append(prism);

  detections.forEach((detection, index) => {
    for (const occurrence of Array.isArray(detection.occurrences) ? detection.occurrences : []) {
      const geometry = occurrence?.geometry ?? {};
      const points = (Array.isArray(geometry.points) ? geometry.points : [])
        .filter((point) => Number.isFinite(point?.x) && Number.isFinite(point?.y))
        .map((point) => turned(point, orientation, width, height));
      const kind = isMatrix(detection) ? 'matrix' : 'linear';
      let quad = geometry.kind === 'quad' && points.length === 4;
      const dots = geometry.kind === 'partial' && points.length > 0; // points that form no known shape
      if (!quad && !dots && !(geometry.kind === 'segment' && points.length === 2)) continue;
      const frame = !quad && !dots && kind === 'linear' ? frameOfBars(image, points, width, height) : null;
      if (frame !== null) {
        points.splice(0, 2, ...frame);
        quad = true;
      }
      if (quad) points.splice(0, 4, ...standClear(points, kind, width));
      const code = String(index + 1);
      const group = node('g', { class: quad ? kind : `${kind} ${dots ? 'dots' : 'line'}`, 'data-code': code });
      group.style.setProperty('--turn', String(Math.min(index, 7)));
      const line = { points: points.map((point) => point.join(',')).join(' '), pathLength: 1 };
      for (const part of dots ? [] : ['halo', 'edge']) {
        group.append(node(quad ? 'polygon' : 'polyline', { class: part, ...line }));
      }
      if (!quad) { // a line of no length with round ends is a dot
        const at = points.map(([x, y]) => `M${x} ${y}h0.01`).join('');
        if (dots) group.append(node('path', { class: 'ends halo', d: at }));
        group.append(node('path', { class: 'ends', d: at }));
      }
      svg.append(group);
      if (detections.length > 1) tags.append(numberTag(code, nameOf(code), kind, points, width, height));
    }
  });
}

// The frame of a code, moved outward. A reader needs the empty margin around a code: a line drawn on
// its edge would stop a phone from scanning the picture on the screen. A barcode needs that margin at
// its two ends, and its first two points are the two ends of one side.
function standClear(points, kind, width) {
  const side = (from, to) => Math.hypot(points[to][0] - points[from][0], points[to][1] - points[from][1]);
  const thin = width * 0.004;
  const [along, across] = kind === 'linear' ? [side(0, 1) * 0.07 + thin, thin]
    : Array(2).fill(Math.min(side(0, 1), side(1, 2)) * 0.07 + thin);
  return points.map((point, index) => {
    const moved = [...point];
    for (const [other, by] of [[index ^ 1, along], [3 - index, across]]) {
      const length = side(other, index) || 1;
      for (const axis of [0, 1]) moved[axis] += (point[axis] - points[other][axis]) / length * by;
    }
    return moved;
  });
}

// The number of a code, clear of the code itself: past its highest left corner, seen from its
// middle, and never outside the image.
function numberTag(code, name, kind, points, width, height) {
  const middle = [0, 1].map((axis) => points.reduce((sum, point) => sum + point[axis], 0) / points.length);
  const corner = [...points].sort((one, other) => (one[0] + one[1]) - (other[0] + other[1]))[0];
  const length = Math.hypot(corner[0] - middle[0], corner[1] - middle[1]) || 1;
  const tag = document.createElement('button');
  tag.type = 'button';
  tag.className = `tag ${kind}`;
  tag.dataset.code = code;
  tag.textContent = code;
  tag.setAttribute('aria-label', name);
  ['left', 'top'].forEach((side, axis) => {
    const at = corner[axis] / (axis === 0 ? width : height) * 100;
    const away = (corner[axis] - middle[axis]) / length * 1.3;
    tag.style[side] = `clamp(1rem, calc(${at.toFixed(3)}% + ${away.toFixed(3)}rem), calc(100% - 1rem))`;
  });
  return tag;
}

// The colour a picture leaves on the page: the hue its vivid pixels share, and how vivid they are.
//
// Each pixel counts as much as it is colourful, so a grey table does not dull the red cup on it.
// Hue and chroma are those of the CSS oklch() function.

const linear = (value) => {
  const part = value / 255;
  return part <= 0.04045 ? part / 12.92 : ((part + 0.055) / 1.055) ** 2.4;
};

// The a and b axes of OKLab, for one sRGB colour of 0 to 255.
function axes(red, green, blue) {
  const [r, g, b] = [linear(red), linear(green), linear(blue)];
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  return [1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
    0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s];
}

const NEUTRAL = { hue: 268, chroma: 0.02 };

// image: an image the page has decoded and may read.
function colourOf(image) {
  const side = 32;
  const canvas = document.createElement('canvas');
  canvas.width = side;
  canvas.height = side;
  const context = canvas.getContext('2d', { willReadFrequently: true });
  try {
    context.drawImage(image, 0, 0, side, side);
    const { data } = context.getImageData(0, 0, side, side);
    let [a, b, weight] = [0, 0, 0];
    for (let at = 0; at < data.length; at += 4) {
      if (data[at + 3] < 128) continue;
      const [x, y] = axes(data[at], data[at + 1], data[at + 2]);
      const strength = Math.hypot(x, y);
      a += x * strength;
      b += y * strength;
      weight += strength;
    }
    if (weight === 0) return NEUTRAL;
    const chroma = Math.hypot(a, b) / weight;
    if (chroma < 0.02) return NEUTRAL;
    return { hue: Math.round((Math.atan2(b, a) * 180 / Math.PI + 360) % 360), chroma: Math.min(0.2, Number(chroma.toFixed(3))) };
  } catch {
    return NEUTRAL; // a picture the page may not read leaves no colour
  }
}

// The page around the scanner: the gallery, the picture with its outlines, one card per code.
//
// It knows nothing of where the engine and the pictures come from, nor of the language of the page.
// The caller hands it all three, so the same file runs in the Vite example, in each of its languages,
// and, joined to another loader, in the CodePen demo.
//
// Three rules hold everywhere below. Decoded text is written as text, never as markup. A decoded
// address opens only when the visitor presses Open, and only when the whole text is one http or
// https address. A card shows the fields the report states and adds no meaning of its own.

const MATRIX = ['qr_code', 'micro_qr_code', 'rectangular_micro_qr_code', 'data_matrix', 'aztec',
  'pdf417', 'maxi_code'];

const MAX_BYTES = 32 * 1024 * 1024;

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
// guide: the address and the language of the page about an image that gave no code.
function startPage({ engine, pictureUrl, words, language, guide }) {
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
      why.href = guide.address;
      why.target = '_blank';
      why.rel = 'noopener';
      why.hreflang = guide.language;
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

// What the page says: `script` in examples/web-vite/texts/en.json.
const WORDS = {
  "formats": {
    "qr_code": "QR Code",
    "micro_qr_code": "Micro QR",
    "rectangular_micro_qr_code": "rMQR",
    "data_matrix": "Data Matrix",
    "aztec": "Aztec",
    "pdf417": "PDF417",
    "maxi_code": "MaxiCode",
    "ean13": "EAN-13",
    "ean8": "EAN-8",
    "upc_a": "UPC-A",
    "upc_e": "UPC-E",
    "code128": "Code 128",
    "code39": "Code 39",
    "code93": "Code 93",
    "codabar": "Codabar",
    "itf": "ITF",
    "telepen": "Telepen",
    "data_bar": "GS1 DataBar",
    "data_bar_limited": "GS1 DataBar Limited",
    "data_bar_expanded": "GS1 DataBar Expanded"
  },
  "comma": ", ",
  "ms": "{value} ms",
  "seconds": "{value} s",
  "loading": "Loading the scanner…",
  "waiting": "Next: {name}.",
  "ready": "Ready to scan",
  "readyHint": "Press a picture, or choose one of yours.",
  "scanning": "Scanning…",
  "searching": {
    "frame": "{name}, quick search.",
    "fast": "{name}, normal search.",
    "full": "{name}, thorough search."
  },
  "searches": {
    "frame": "The lightest search, made for camera images.",
    "fast": "Searches more than Quick and scores the first code.",
    "full": "Searches the most and scores the first code."
  },
  "found": {
    "one": "{count} code found",
    "other": "{count} codes found"
  },
  "none": "No code found",
  "unlisted": "No code listed",
  "where": "in {name}, in {time}.",
  "whereSized": "in {name}, {width} × {height} pixels, in {time}.",
  "stopped": "in {name}, but the scan stopped before its end, so the image may still hold one.",
  "maybeMore": "The image may hold more.",
  "next": {
    "title": "What to try next",
    "frame": "The quick search does not try everything.",
    "fast": "The normal search does not try everything.",
    "thorough": "Run the thorough search",
    "closer": "Take the picture closer and straight, without glare, and keep the plain margin around the code.",
    "another": "Choose another image",
    "guide": "Read the guide, with pictures: ",
    "guideName": "Why a QR code or a barcode does not scan",
    "guideEnd": ".",
    "sample": "See what a scan shows on a picture that holds two codes.",
    "scan": "Scan {name}"
  },
  "kinds": {
    "url": "Web address",
    "wifi": "Wi-Fi network",
    "digitalLink": "GS1 Digital Link",
    "internal": "Number for internal use",
    "product": "Product number",
    "gs1": "GS1 data",
    "contact": "Contact",
    "event": "Calendar event",
    "email": "Email",
    "sms": "Text message",
    "tel": "Phone number",
    "geo": "Location",
    "payment": "Payment address",
    "text": "Text",
    "none": "No text"
  },
  "fields": {
    "network": "Network",
    "password": "Password",
    "security": "Security",
    "hidden": "Hidden network",
    "yes": "yes",
    "gtin": "GTIN",
    "check": "Check",
    "name": "Name",
    "phone": "Phone",
    "email": "Email",
    "address": "Address",
    "to": "To",
    "subject": "Subject",
    "message": "Message",
    "number": "Number",
    "latitude": "Latitude",
    "longitude": "Longitude",
    "scheme": "Scheme",
    "amount": "Amount"
  },
  "elements": {
    "10": "Batch or lot",
    "11": "Made, yymmdd",
    "15": "Best before, yymmdd",
    "17": "Expires, yymmdd",
    "21": "Serial number"
  },
  "element": "GS1 ({ai})",
  "unique": {
    "region": "It is unique inside one region only.",
    "company": "It is unique inside one company only."
  },
  "places": {
    "one": "In {count} place on the image.",
    "other": "In {count} places on the image."
  },
  "noText": "This code holds no text.",
  "line": "The line on the picture is where the scanner read across the bars.",
  "dots": "The dots on the picture are the points the scanner measured. It could not confirm the edge of this code.",
  "tag": "Code {code}: go to its card",
  "open": "Open {host}",
  "newTab": " in a new tab",
  "quality": "Scan quality {value} out of 100, {grade}",
  "grades": {
    "excellent": "excellent",
    "good": "good",
    "acceptable": "acceptable",
    "fair": "fair",
    "poor": "poor"
  },
  "copy": "Copy",
  "copyAll": "Copy all",
  "copied": "Copied",
  "notCopied": "Not copied",
  "copyRefused": "The browser refused the copy. The text is selected: copy it with the keyboard.",
  "copies": {
    "text": " the text",
    "code": " the text of code {number}",
    "network": " the network",
    "password": " the password",
    "install": " the install command",
    "snippet": " the example"
  },
  "saidCopied": {
    "text": "Copied the text.",
    "code": "Copied the text of code {number}.",
    "network": "Copied the network.",
    "password": "Copied the password.",
    "install": "Copied the install command.",
    "snippet": "Copied the example."
  },
  "chosenAlt": "The chosen image, {name}",
  "pasted": "the pasted image",
  "clipboardEmpty": "The clipboard holds no image. Copy one, then paste it here.",
  "clipboardRefused": "The browser did not hand over the clipboard. Press Ctrl+V, or ⌘V on a Mac.",
  "tooLarge": "This image is too large",
  "tooLargeHint": "{name} is larger than 32 MiB. Choose a smaller image.",
  "fileUnread": "The file could not be read",
  "fileUnreadHint": "{name} could not be read. Choose it again.",
  "pictureUnread": "The picture did not load",
  "pictureUnreadHint": "Nothing was scanned, because {cause}. Reload the page to try again, or choose an image of your own.",
  "causes": {
    "unreachable": "its address could not be reached",
    "status": "the server answered HTTP {status}",
    "type": "the server did not send the picture",
    "changed": "the server sent another file in its place"
  },
  "notLoaded": "The scanner did not load",
  "notLoadedHint": "Nothing was scanned. Reload the page to try again.",
  "noWorker": "The scanner worker did not start.",
  "refused": "This file cannot be scanned",
  "refusals": {
    "QRS-001": "{name} is not an image the scanner can read. Choose a PNG, JPEG, WebP or GIF file. ({code})",
    "QRS-002": "{name} is too wide or too high for the scanner. Choose a smaller image. ({code})",
    "QRS-003": "{name} has too many pixels for the scanner. Choose a smaller image. ({code})"
  },
  "refusedOther": "{name} was refused: {message} ({code})",
  "fault": "The scanner stopped",
  "faultHint": "It stopped while scanning {name}. Reload the page before scanning again. ({message})",
  "comparing": "Scanning {name} with each search…",
  "compareNone": "none",
  "compared": "The codes read in {name}, and the time each scan took on this device.",
  "compareStopped": "The comparison stopped: {message}"
};

  function start() {
    const pictureUrl = (name, small) => `${PICTURES_URL}${name}${small ? '-thumb.webp' : '.jpg'}`;
    showPackage();
    const guide = { address: 'https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/fix-a-code/code-not-scanning', language: 'en' };
    startPage({ engine: loadEngine(), pictureUrl, words: WORDS, language: 'en', guide });
  }

  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', start);
  else start();
})();
