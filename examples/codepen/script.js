// QR Code & Barcode Scanner, browser image demo for CodePen. MIT License.
//
// This file is glue only. The scanner engine is the published npm package
// @qrcode-ai-com/qrcode-barcode-scanner-wasm 0.14.1, loaded from jsDelivr at that exact version
// and licensed MIT AND Apache-2.0, with the GS1 NOTICE (source: tag v0.14.1 of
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
(function () {
  'use strict';
  if (window.qrscanCodepenDemo) return;
  window.qrscanCodepenDemo = true;

  var VERSION = '0.14.1';
  var PACKAGE = '@qrcode-ai-com/qrcode-barcode-scanner-wasm';
  var CDN = 'https://cdn.jsdelivr.net/npm/' + PACKAGE + '@' + VERSION + '/';
  var AUTO_URL = CDN + 'auto.js';
  var WASM_URL = CDN + 'qrcode-barcode-scanner_bg.wasm';
  var PACKAGE_JSON_URL = CDN + 'package.json';
  // wasm.sha256 of the package's build-info.json at 0.14.1.
  var WASM_SHA256 = 'b1cac1d54aaa8073a7cb7e69da4ac041a0bacf6602b7df95d45488451fe046a3';
  // The tagged sample through jsDelivr's GitHub files, which carry CORS headers and do not answer
  // HTTP 429 to busy shared addresses as raw.githubusercontent.com does.
  var SAMPLE_URL = 'https://cdn.jsdelivr.net/gh/qrcode-ai-com/qrcode-barcode-scanner-rust@' +
    'v0.14.1/fixtures/symbology/mixed-code128-qr.png';
  var SAMPLE_SHA256 = 'c636e8d56df483ff1ec06dbe9b5bcba226c579f8fc1c3d10c4ccf4e100762ec8';
  var SAMPLE_CODES = ['code128:STOCK-4827', 'qr_code:https://qrc-ai.com/76xMa'];
  var SAMPLE_NAME = 'mixed-code128-qr.png';
  var PROFILES = ['fast', 'frame', 'full'];
  // One line for each profile, shown under the three buttons when it is the selected one.
  var PROFILE_LINES = {
    fast: 'Searches less than Full.',
    frame: 'Only reads, as for camera frames.',
    full: 'Searches the most, and scores how well a QR code scans.',
  };
  // The names people know the formats by. A format that is not listed shows the report's own name.
  var LABELS = {
    qr_code: 'QR Code', micro_qr_code: 'Micro QR', rectangular_micro_qr_code: 'rMQR',
    data_matrix: 'Data Matrix', aztec: 'Aztec', pdf417: 'PDF417', maxi_code: 'MaxiCode',
    ean13: 'EAN-13', ean8: 'EAN-8', upc_a: 'UPC-A', upc_e: 'UPC-E', code128: 'Code 128',
    code39: 'Code 39', code93: 'Code 93', codabar: 'Codabar', itf: 'ITF', telepen: 'Telepen',
    data_bar: 'GS1 DataBar', data_bar_limited: 'GS1 DataBar Limited',
    data_bar_expanded: 'GS1 DataBar Expanded',
  };
  // The formats drawn in the colour of the 2D codes. Every other one has the colour of the barcodes.
  var MATRIX = ['qr_code', 'micro_qr_code', 'rectangular_micro_qr_code', 'data_matrix', 'aztec', 'pdf417', 'maxi_code'];
  // The inputs a visitor can put right, by error code: what is wrong with the file, then what to do.
  var REFUSED = {
    'QRS-001': 'is not an image the scanner can read. Choose a PNG, JPEG, WebP or GIF file.',
    'QRS-002': 'is too wide or too high for the scanner. Choose a smaller image.',
    'QRS-003': 'has too many pixels for the scanner. Choose a smaller image.',
  };
  // 0: no time budget, so a scan always runs to its end and a report is never cut short.
  var BUDGET_MS = 0;
  var MAX_BYTES = 32 * 1024 * 1024;
  var WORKER_START_MS = 60000;
  var SVG = 'http://www.w3.org/2000/svg';

  // The worker: the package's loader, given the verified bytes, and one scan at a time.
  var WORKER_SOURCE = [
    "import { createScannerLoader } from '" + AUTO_URL + "';",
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

  var byId = function (id) { return document.getElementById(id); };
  var view = null;
  var engine = null; // { runtime, version, scan(bytes, profile) -> Promise<reply> }
  var failed = false; // the scanner did not load, and will not before the page is reloaded
  var scans = 0;
  // What to scan: { name, caption, alt, note, open() -> Promise<Blob> }, a file or the sample.
  var chosen = null;
  var shown = null; // the one whose image is on the page
  var previewUrl = null;
  var sample = null; // the promise of the checked sample
  var compared = false;

  function element(tag, className, text) {
    var node = document.createElement(tag);
    if (className) node.className = className;
    if (text !== undefined) node.textContent = text;
    return node;
  }

  function hex(buffer) {
    return Array.prototype.map.call(new Uint8Array(buffer), function (byte) {
      return byte.toString(16).padStart(2, '0');
    }).join('');
  }

  function sha256(bytes) {
    return crypto.subtle.digest('SHA-256', bytes).then(hex);
  }

  function fetchBytes(url) {
    return fetch(url).then(function (response) {
      if (!response.ok) throw new Error('HTTP ' + response.status + ' for ' + url);
      return response.arrayBuffer();
    });
  }

  function describe(error) {
    var object = error !== null && typeof error === 'object';
    var message = object && error.message !== undefined ? String(error.message) : String(error);
    var qrs = /\[(QRS-\d{3})\]/.exec(message);
    return { name: object && error.name ? String(error.name) : 'Error', message: message,
      code: object && typeof error.code === 'string' ? error.code : null, qrs: qrs ? qrs[1] : null };
  }

  // One place writes the result region: its state, the summary and the cards, all as text.
  function show(state, summary, details) {
    var extra = details || {};
    view.result.dataset.state = state;
    view.result.dataset.scan = String(scans);
    if (extra.error) view.result.dataset.error = extra.error; else delete view.result.dataset.error;
    if (extra.code) view.result.dataset.code = extra.code; else delete view.result.dataset.code;
    view.summary.textContent = summary;
    if (extra.keep) return; // the cards and the report of the same image stay until the new ones
    if (!extra.report) view.reportJson.textContent = '';
    view.reportDetails.hidden = !extra.report;
    view.outlines.replaceChildren();
    view.outlineTags.replaceChildren();
    view.detections.replaceChildren.apply(view.detections, extra.items || []);
  }

  function duration(ms) {
    return ms < 1000 ? Math.round(ms) + ' ms' : (ms / 1000).toFixed(1) + ' s';
  }

  function codesOf(report) {
    var detections = Array.isArray(report.detections) ? report.detections : [];
    return detections.map(function (detection) {
      var content = detection.content || {};
      return String(detection.symbology) + ':' + String(content.text);
    }).sort();
  }

  // The list is complete when the time budget cut nothing and no capacity left a read or a
  // content out. Only then does an empty list prove that the image holds no code.
  function complete(report) {
    var trace = report.trace !== null && typeof report.trace === 'object' ? report.trace : {};
    var saturation = trace.saturation !== null && typeof trace.saturation === 'object'
      ? trace.saturation : {};
    return trace.budget_exhausted === false && saturation.reads === false &&
      saturation.detections === false;
  }

  function family(detection) {
    return MATRIX.indexOf(detection.symbology) >= 0 ? 'matrix' : 'linear';
  }

  // The address of a decoded text that is one whole http or https address, and nothing else.
  function webAddress(text) {
    if (!/^https?:\/\/[^\s\u0000-\u001f\u007f]+$/i.test(text)) return null;
    try { return new URL(text); } catch (error) { return null; }
  }

  // The clipboard API first. A frame that refuses it still allows the older command.
  function copyText(text) {
    var direct = navigator.clipboard && navigator.clipboard.writeText
      ? navigator.clipboard.writeText(text) : Promise.reject(new Error('no clipboard API'));
    return direct.catch(function () {
      var focused = document.activeElement;
      var area = element('textarea', 'offstage');
      area.value = text;
      document.body.appendChild(area);
      area.select();
      var exact = function (event) { // a text area changes line ends: hand over the text itself
        event.clipboardData.setData('text/plain', text);
        event.preventDefault();
      };
      document.addEventListener('copy', exact);
      var done = document.execCommand('copy');
      document.removeEventListener('copy', exact);
      area.remove();
      if (focused) focused.focus({ preventScroll: true });
      if (!done) throw new Error('the browser refused the copy');
    });
  }

  function copyButton(text, value, describedBy) {
    var button = element('button', 'button copy', 'Copy');
    var timer = null;
    button.type = 'button';
    button.setAttribute('aria-describedby', describedBy);
    button.addEventListener('click', function () {
      copyText(text).then(function () {
        button.textContent = 'Copied';
        view.notice.textContent = 'Copied.';
      }, function () {
        getSelection().selectAllChildren(value);
        button.textContent = 'Not copied';
        view.notice.textContent = 'The browser refused the copy. The text is selected: copy it with the keyboard.';
      }).then(function () {
        clearTimeout(timer);
        timer = setTimeout(function () {
          button.textContent = 'Copy';
          view.notice.textContent = '';
        }, 2000);
      });
    });
    return button;
  }

  // One card: the format, the exact text, Copy, and Open for a web address. With several codes, the
  // number on the card is the one beside its outline.
  function renderDetection(detection, index, detections) {
    var text = (detection.content || {}).text;
    var known = typeof text === 'string' && text !== '';
    var id = 'code-' + (index + 1);
    var places = Array.isArray(detection.occurrences) ? detection.occurrences.length : 0;
    var item = element('li', 'card ' + family(detection));
    var head = element('header');
    var title = element('h3', 'symbology', LABELS[detection.symbology] || String(detection.symbology));
    title.id = id;
    if (detections.length > 1) head.appendChild(element('span', 'tag', String(index + 1)));
    head.appendChild(title);
    item.appendChild(head);
    if (places > 1) item.appendChild(element('p', 'places muted', 'In ' + places + ' places on the image.'));
    if (!known) {
      item.appendChild(element('p', 'muted', 'This code holds no text.'));
      return item;
    }
    var value = element('pre', 'value', text);
    var actions = element('div', 'actions');
    var address = webAddress(text);
    item.appendChild(value);
    actions.appendChild(copyButton(text, value, id));
    if (address !== null) {
      // The host is the one the browser goes to, whatever the text looks like.
      var link = element('a', 'button open', 'Open ' + address.host);
      link.href = address.href;
      link.target = '_blank';
      link.rel = 'noopener noreferrer nofollow';
      link.appendChild(element('span', 'offstage', ' in a new tab'));
      actions.appendChild(link);
    }
    item.appendChild(actions);
    // A card that scrolls under a pointer at rest is not pointed at: only a movement counts.
    item.addEventListener('mousemove', function (event) {
      if (event.movementX !== 0 || event.movementY !== 0) pointAt(index);
    });
    item.addEventListener('mouseleave', function () { pointAt(null); });
    item.addEventListener('focusin', function () { pointAt(index); });
    item.addEventListener('focusout', function () { pointAt(null); });
    return item;
  }

  // The outline of the card under the pointer or the focus stays; the others step back.
  function pointAt(index) {
    [view.outlines, view.outlineTags].forEach(function (layer) {
      Array.prototype.forEach.call(layer.children, function (node) {
        node.classList.toggle('dim', index !== null && node.dataset.code !== String(index + 1));
      });
    });
  }

  // The EXIF orientation of a JPEG, 1 to 8; 1, as stored, for every other file. The report counts
  // pixels in the stored image, and a browser turns a phone photo before it shows it.
  function orientationOf(buffer) {
    var data = new DataView(buffer);
    if (data.byteLength < 4 || data.getUint16(0) !== 0xffd8) return 1;
    var at = 2;
    while (at + 4 <= data.byteLength) {
      var marker = data.getUint16(at);
      if (marker < 0xff01 || marker === 0xffda) return 1;
      if (marker === 0xffe1 && at + 18 <= data.byteLength && data.getUint32(at + 4) === 0x45786966) {
        var tiff = at + 10;
        var little = data.getUint16(tiff) === 0x4949;
        var entries = tiff + data.getUint32(tiff + 4, little);
        if (entries + 2 > data.byteLength) return 1;
        var count = data.getUint16(entries, little);
        for (var index = 0; index < count; index += 1) {
          var entry = entries + 2 + index * 12;
          if (entry + 10 > data.byteLength) return 1;
          if (data.getUint16(entry, little) === 0x0112) {
            var value = data.getUint16(entry + 8, little);
            return value >= 1 && value <= 8 ? value : 1;
          }
        }
        return 1;
      }
      at += 2 + data.getUint16(at + 2);
    }
    return 1;
  }

  // A point of the stored image, in the displayed one of this width and height.
  function turned(point, orientation, width, height) {
    var x = point.x;
    var y = point.y;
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

  function shape(tag, className, attributes) {
    var node = document.createElementNS(SVG, tag);
    node.setAttribute('class', className);
    Object.keys(attributes).forEach(function (name) { node.setAttribute(name, attributes[name]); });
    return node;
  }

  // Each place the scanner measured, over the image: four corners for a 2D code, a line for a
  // barcode. A code without a measured place has a card and no outline.
  function drawOutlines(detections, orientation) {
    var width = view.previewImage.naturalWidth;
    var height = view.previewImage.naturalHeight;
    if (view.previewImage.hidden || !width || !height) return;
    view.outlines.setAttribute('viewBox', '0 0 ' + width + ' ' + height);
    detections.forEach(function (detection, index) {
      (Array.isArray(detection.occurrences) ? detection.occurrences : []).forEach(function (occurrence) {
        var geometry = occurrence.geometry || {};
        var points = (Array.isArray(geometry.points) ? geometry.points : [])
          .filter(function (point) { return point && isFinite(point.x) && isFinite(point.y); })
          .map(function (point) { return turned(point, orientation, width, height); });
        var quad = geometry.kind === 'quad' && points.length === 4;
        if (!quad && !(geometry.kind === 'segment' && points.length === 2)) return;
        var group = shape('g', family(detection), {});
        var line = { points: points.map(function (point) { return point.join(','); }).join(' ') };
        group.dataset.code = String(index + 1);
        group.appendChild(shape(quad ? 'polygon' : 'polyline', 'halo', line));
        group.appendChild(shape(quad ? 'polygon' : 'polyline', 'edge', line));
        // A line of no length with round ends is a dot that keeps its size at every scale.
        group.appendChild(shape('path', 'points', { d: points.map(function (point) {
          return 'M' + point.join(' ') + 'h0.01';
        }).join('') }));
        view.outlines.appendChild(group);
        if (detections.length > 1) {
          var corner = points.slice().sort(function (a, b) { return (a[0] + a[1]) - (b[0] + b[1]); })[0];
          var tag = element('span', 'tag ' + family(detection), String(index + 1));
          tag.dataset.code = String(index + 1);
          // Clear of the code: outside the corner of a 2D code, under the line of a barcode. Never
          // outside the image.
          tag.style.left = 'clamp(0px, calc(' + corner[0] / width * 100 + '% - ' + (quad ? '1.75rem' : '4px') + '), calc(100% - 1.375rem))';
          tag.style.top = 'clamp(0px, calc(' + corner[1] / height * 100 + '% ' + (quad ? '- 1.75rem' : '+ 0.5rem') + '), calc(100% - 1.375rem))';
          view.outlineTags.appendChild(tag);
        }
      });
    });
  }

  function showReport(reply, source, profile, orientation) {
    var report = reply.report;
    view.reportJson.textContent = JSON.stringify(report, null, 2);
    view.reportJson.dataset.scan = String(scans);
    view.reportJson.dataset.profile = profile;
    var detections = Array.isArray(report.detections) ? report.detections : [];
    var whole = complete(report);
    if (detections.length === 0) {
      show(whole ? 'empty' : 'inconclusive', whole
        ? 'No code found in ' + source.name + ', in ' + duration(reply.ms) + '. If you can see one in it, try a sharper or closer picture.'
        : 'No code listed for ' + source.name + ', but the scan stopped before its end, so the image may still hold one.',
        { report: true });
      return;
    }
    var count = detections.length === 1 ? '1 code' : detections.length + ' codes';
    show('result', count + ' found in ' + source.name + ', in ' + duration(reply.ms) + '.' + (whole ? '' : ' The image may hold more.'),
      { items: detections.map(renderDetection), report: true });
    drawOutlines(detections, orientation);
    // A long text scrolls inside its card: the keyboard must reach it.
    Array.prototype.forEach.call(view.detections.querySelectorAll('.value'), function (value) {
      if (value.scrollHeight > value.clientHeight + 1) value.tabIndex = 0;
    });
  }

  function showError(reply, name, profile) {
    var error = reply.error || {};
    view.reportJson.dataset.scan = String(scans);
    view.reportJson.dataset.profile = profile;
    if (reply.phase === 'scan' && error.qrs) {
      show('error', 'Input error (' + error.qrs + '): ' + name + ' ' +
        (REFUSED[error.qrs] || 'was refused by the scanner. ' + error.message),
        { error: 'input', code: error.qrs });
      return;
    }
    show('error', 'Scanner error: ' + name + ' could not be scanned (' + (error.message || 'no details') +
      '). Reload the page before scanning again.',
      { error: reply.phase === 'load' ? 'loading' : 'fault', code: error.code });
  }

  function calm() {
    return window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  }

  // Once something is chosen, the viewfinder gives its room to the result: it shrinks in place, or
  // goes beside the title in a wide window.
  function makeRoom() {
    if (view.firstScreen.classList.contains('used')) return;
    var before = view.dropZone.getBoundingClientRect();
    view.firstScreen.classList.add('used');
    var after = view.dropZone.getBoundingClientRect();
    if (calm() || !view.dropZone.animate) return;
    view.dropZone.animate(after.width === before.width
      ? [{ height: before.height + 'px' }, { height: after.height + 'px' }]
      : [{ opacity: 0 }, { opacity: 1 }], { duration: 260, easing: 'cubic-bezier(0.2, 0.8, 0.3, 1)' });
  }

  // Bring the result into the window by the shortest way, and only when a part of it is outside.
  function bringIntoView() {
    var margin = 16;
    var top = view.summary.getBoundingClientRect().top;
    var last = view.resultBody.hidden ? view.summary : view.detections.lastElementChild || view.stage;
    var bottom = Math.max(last.getBoundingClientRect().bottom,
      view.resultBody.hidden ? 0 : view.stage.getBoundingClientRect().bottom);
    var room = window.innerHeight;
    if (top >= 0 && bottom <= room) return;
    var fits = bottom - top + 2 * margin <= room;
    window.scrollBy({ top: fits && top >= margin ? bottom - room + margin : top - margin,
      behavior: calm() ? 'auto' : 'smooth' });
  }

  // The image is shown from memory: it never leaves the browser. The promise settles once the
  // browser has shown it, or has said that it cannot.
  function preview(source, blob) {
    if (shown === source) return source.displayed;
    shown = source;
    if (previewUrl !== null) URL.revokeObjectURL(previewUrl);
    previewUrl = URL.createObjectURL(blob);
    var size = blob.size < 1024 ? blob.size + ' bytes'
      : blob.size < 1048576 ? Math.round(blob.size / 1024) + ' KiB' : (blob.size / 1048576).toFixed(1) + ' MiB';
    view.previewCaption.textContent = source.caption + ', ' + size;
    source.displayed = new Promise(function (resolve) {
      view.previewImage.onload = function () {
        view.previewCaption.textContent = source.caption + ', ' + view.previewImage.naturalWidth + ' × ' +
          view.previewImage.naturalHeight + ' pixels, ' + size;
        resolve();
      };
      view.previewImage.onerror = function () {
        view.stage.hidden = true;
        view.previewCaption.textContent += '. This browser cannot show it; the scanner reads the file itself.';
        resolve();
      };
    });
    view.stage.hidden = false;
    view.previewImage.alt = source.alt;
    view.previewImage.src = previewUrl;
    view.resultBody.hidden = false;
    return source.displayed;
  }

  // Scan what is chosen, with the selected profile. byHand: the visitor just chose it, so the page
  // makes room for the result and brings it into view. Another profile changes nothing but the
  // cards, and the page stays where it is.
  function scanChosen(byHand) {
    var source = chosen;
    var profile = view.profile.value;
    scans += 1;
    var serial = scans;
    if (byHand) makeRoom();
    var bringHere = function () {
      if (!byHand || serial !== scans) return;
      var moving = view.dropZone.getAnimations ? view.dropZone.getAnimations() : [];
      Promise.all(moving.map(function (animation) { return animation.finished; }))
        .then(bringIntoView, bringIntoView);
    };
    view.resultBody.style.minHeight = view.resultBody.hidden ? '' : view.resultBody.offsetHeight + 'px';
    var finish = function () { view.resultBody.style.minHeight = ''; bringHere(); };
    if (failed) {
      show('error', 'Nothing was scanned: the scanner did not load. Reload the page to try again.', { error: 'loading' });
      finish();
      return;
    }
    if (engine === null) { // start() scans it as soon as the scanner has loaded
      show('loading', 'Loading the scanner. Next: ' + source.name + '…');
    } else {
      show('scanning', 'Scanning ' + source.name + source.note + ' with the ' + profile + ' profile…',
        { keep: shown === source });
    }
    var orientation = 1;
    source.open().then(function (blob) {
      if (serial !== scans) return null;
      if (blob.size > MAX_BYTES) return { ok: false, phase: 'size' };
      var displayed = preview(source, blob);
      if (engine === null) return null;
      return blob.arrayBuffer().then(function (bytes) {
        orientation = orientationOf(bytes);
        return engine.scan(bytes, profile);
      }).then(function (reply) {
        return displayed.then(function () { return reply; });
      });
    }).catch(function (error) {
      return { ok: false, phase: 'read', error: describe(error) };
    }).then(function (reply) {
      if (reply === null || serial !== scans) return; // a newer image or profile replaced this scan
      if (reply.ok) showReport(reply, source, profile, orientation);
      else if (reply.phase === 'size') show('error', 'Input error: ' + source.name + ' is larger than 32 MiB. Choose a smaller image.', { error: 'input' });
      else if (reply.phase === 'read') show('error', 'Input error: ' + source.unread(reply.error), { error: 'input' });
      else showError(reply, source.name, profile);
      // Beside an error, no image of an earlier choice, and no empty frame for a file that is not one.
      if (!reply.ok && (shown !== source || view.stage.hidden)) {
        shown = null;
        view.resultBody.hidden = true;
      }
      finish();
    });
  }

  function chooseFile(file, note) {
    chosen = {
      name: file.name, caption: file.name, alt: 'The chosen image, ' + file.name, note: note,
      open: function () { return Promise.resolve(file); },
      unread: function () { return file.name + ' could not be read. Choose it again.'; },
    };
    scanChosen(true);
  }

  // The tagged sample, fetched once, when someone asks for it. Other bytes are refused.
  function openSample() {
    if (sample === null) {
      sample = fetchBytes(SAMPLE_URL).then(function (bytes) {
        return sha256(bytes).then(function (digest) {
          if (digest !== SAMPLE_SHA256) throw new Error('its SHA-256 is ' + digest + ', not the pinned one');
          return new Blob([bytes], { type: 'image/png' });
        });
      });
      sample.catch(function () { sample = null; }); // the next press fetches it again
    }
    return sample;
  }

  function chooseSample() {
    chosen = {
      name: 'the sample', caption: SAMPLE_NAME, note: '', open: openSample,
      alt: 'The sample: a Code 128 barcode on the left and a QR code on the right',
      unread: function (error) {
        return 'the sample could not be loaded (' + error.message + '). Try again, or choose an image of yours.';
      },
    };
    scanChosen(true);
  }

  // The package's loader in a module worker, given the verified module bytes.
  function workerEngine(wasm) {
    return new Promise(function (resolve, reject) {
      var source = URL.createObjectURL(new Blob([WORKER_SOURCE], { type: 'text/javascript' }));
      var worker;
      try { worker = new Worker(source, { type: 'module' }); } catch (error) { reject(error); return; }
      var pending = new Map();
      var last = 0;
      var started = false;
      var timer = setTimeout(function () {
        if (!started) { worker.terminate(); reject(new Error('the scanner worker did not answer')); }
      }, WORKER_START_MS);
      function request(message, transfer) {
        last += 1;
        var id = last;
        return new Promise(function (done) {
          pending.set(id, done);
          message.id = id;
          worker.postMessage(message, transfer || []);
        });
      }
      worker.onmessage = function (event) {
        var reply = event.data || {};
        var done = pending.get(reply.id);
        if (done === undefined) return;
        pending.delete(reply.id);
        done(reply);
      };
      worker.onerror = function (event) {
        event.preventDefault();
        if (!started) { clearTimeout(timer); worker.terminate(); reject(new Error(event.message || 'the scanner worker did not start')); return; }
        pending.forEach(function (done) { done({ ok: false, phase: 'scan', error: { name: 'WorkerError', message: event.message || 'the scanner worker stopped' } }); });
        pending.clear();
      };
      var copy = wasm.slice(0);
      request({ type: 'load', wasm: copy }, [copy]).then(function (reply) {
        started = true;
        clearTimeout(timer);
        if (!reply.ok) { worker.terminate(); reject(new Error(reply.error.message)); return; }
        resolve({
          runtime: 'a module worker',
          version: String(reply.version),
          scan: function (bytes, profile) {
            var data = bytes.slice(0);
            return request({ type: 'scan_image', bytes: data, profile: profile, budgetMs: BUDGET_MS }, [data]);
          },
        });
      });
    });
  }

  // The same loader on the page, for a sandbox that refuses a Blob module worker.
  function pageEngine(wasm) {
    return import(AUTO_URL).then(function (auto) {
      var url = URL.createObjectURL(new Blob([wasm], { type: 'application/wasm' }));
      return auto.createScannerLoader({ wasmUrl: url })();
    }).then(function (scanner) {
      var queue = Promise.resolve();
      return {
        runtime: 'the page (no worker)',
        version: String(scanner.version()),
        scan: function (bytes, profile) {
          var run = queue.then(function () {
            var started = performance.now();
            try {
              var report = scanner.scan_image(new Uint8Array(bytes), profile, undefined, undefined, BUDGET_MS);
              return { ok: true, report: report, ms: performance.now() - started };
            } catch (error) {
              return { ok: false, phase: 'scan', error: describe(error) };
            }
          });
          queue = run;
          return run;
        },
      };
    });
  }

  function sampleRow(profile) {
    return view.sample.querySelector('tr[data-profile="' + profile + '"]');
  }

  // The sample in the three profiles, once, when the comparison is opened and the scanner is loaded.
  function compareProfiles() {
    if (compared || failed || !view.compare.open) return;
    if (engine === null) {
      view.sampleStatus.textContent = 'The comparison starts when the scanner has loaded.';
      return;
    }
    compared = true;
    delete view.sampleStatus.dataset.state;
    view.sampleStatus.textContent = 'Scanning the sample in the three profiles…';
    openSample().then(function (blob) { return blob.arrayBuffer(); }).then(function (bytes) {
      var passed = 0;
      return PROFILES.reduce(function (chain, profile) {
        return chain.then(function () {
          var row = sampleRow(profile);
          row.querySelector('.codes').textContent = 'scanning';
          return engine.scan(bytes, profile).then(function (reply) {
            if (!reply.ok) {
              row.dataset.state = 'fail';
              row.querySelector('.codes').textContent = 'error: ' + reply.error.message;
              return;
            }
            var codes = codesOf(reply.report);
            var trace = reply.report.trace || {};
            var ok = codes.join('\n') === SAMPLE_CODES.join('\n') && trace.budget_exhausted === false;
            if (ok) passed += 1;
            row.dataset.state = ok ? 'pass' : 'fail';
            row.dataset.codes = JSON.stringify(codes);
            row.dataset.budgetExhausted = String(trace.budget_exhausted);
            row.dataset.engine = reply.report.versions ? String(reply.report.versions.scanner) : '';
            // The two expected codes by their format; anything else with its text.
            row.querySelector('.codes').textContent = reply.report.detections.map(function (detection) {
              var label = LABELS[detection.symbology] || String(detection.symbology);
              return ok ? label : label + ': ' + String((detection.content || {}).text);
            }).join(', ') || 'none';
            row.querySelector('.ms').textContent = duration(reply.ms);
            row.querySelector('.complete').textContent = complete(reply.report) ? 'yes' : 'not proven';
          });
        });
      }, Promise.resolve()).then(function () {
        var all = passed === PROFILES.length;
        view.sampleStatus.dataset.state = all ? 'pass' : 'fail';
        view.sampleStatus.textContent = all
          ? 'Both codes of the sample were read, in each of the three profiles.'
          : 'The sample did not return both codes in every profile.';
      });
    }).catch(function (error) {
      compared = false;
      view.sampleStatus.dataset.state = 'error';
      view.sampleStatus.textContent = 'The sample could not be loaded (' + error.message +
        '). Close this comparison and open it again to retry.';
    });
  }

  function showPackage() {
    return fetch(PACKAGE_JSON_URL).then(function (response) {
      if (!response.ok) throw new Error('HTTP ' + response.status);
      return response.json();
    }).then(function (manifest) {
      view.packageName.textContent = String(manifest.name);
      view.packageVersion.textContent = String(manifest.version);
    }, function (error) {
      view.packageName.textContent = 'unavailable (' + error.message + ')';
      view.packageVersion.textContent = 'unavailable';
    });
  }

  function start() {
    view = {
      firstScreen: byId('first-screen'), dropZone: byId('drop-zone'), file: byId('file'),
      profile: byId('profile'), profileHint: byId('profile-hint'),
      profileButtons: document.querySelectorAll('input[name="profile-choice"]'),
      result: byId('result'), summary: byId('summary'), resultBody: byId('result-body'),
      stage: byId('stage'), previewImage: byId('preview-image'), previewCaption: byId('preview-caption'),
      outlines: byId('outlines'), outlineTags: byId('outline-tags'), detections: byId('detections'),
      notice: byId('notice'), reportJson: byId('report-json'), reportDetails: byId('report-details'),
      compare: byId('compare'), sample: byId('sample-table'), sampleStatus: byId('sample-status'),
      packageName: byId('package-name'), packageVersion: byId('package-version'),
      wasmSha256: byId('wasm-sha256'), engineVersion: byId('engine-version'), runtime: byId('runtime'),
    };
    show('loading', 'Loading the scanner…');
    showPackage();
    fetchBytes(WASM_URL).then(function (wasm) {
      return sha256(wasm).then(function (digest) {
        view.wasmSha256.textContent = digest;
        if (digest !== WASM_SHA256) throw new Error('the module has SHA-256 ' + digest + ', not the pinned ' + WASM_SHA256);
        return workerEngine(wasm).catch(function () { return pageEngine(wasm); });
      });
    }).then(function (loaded) {
      engine = loaded;
      view.engineVersion.textContent = engine.version;
      view.runtime.textContent = engine.runtime;
      if (chosen !== null) scanChosen(true);
      else show('ready', 'Ready to scan.');
      compareProfiles();
    }).catch(function (error) {
      failed = true;
      show('error', 'Loading error: the scanner did not load, so nothing was scanned (' + error.message +
        '). Reload the page to try again.', { error: 'loading' });
      view.engineVersion.textContent = 'not loaded';
      view.sampleStatus.dataset.state = 'error';
      view.sampleStatus.textContent = 'The sample was not scanned: the scanner did not load.';
    });

    view.file.addEventListener('change', function () {
      var file = view.file.files && view.file.files[0];
      if (file) chooseFile(file, '');
      view.file.value = ''; // the same file can be chosen again
    });
    byId('scan-sample').addEventListener('click', chooseSample);
    // The whole box opens the file picker; its two buttons keep their own action.
    view.dropZone.addEventListener('click', function (event) {
      if (!event.target.closest('input, label, button')) view.file.click();
    });
    // The three buttons and the #profile list hold one choice.
    view.profileButtons.forEach(function (button) {
      button.addEventListener('change', function () {
        view.profile.value = button.value;
        view.profile.dispatchEvent(new Event('change'));
      });
    });
    view.profile.addEventListener('change', function () {
      view.profileButtons.forEach(function (button) { button.checked = button.value === view.profile.value; });
      view.profileHint.textContent = PROFILE_LINES[view.profile.value];
      if (chosen !== null) scanChosen(false);
    });
    view.compare.addEventListener('toggle', compareProfiles);
    // A file dropped outside the box would make the browser open it in place of this page.
    window.addEventListener('dragover', function (event) { event.preventDefault(); });
    window.addEventListener('drop', function (event) { event.preventDefault(); });
    ['dragenter', 'dragover'].forEach(function (type) {
      view.dropZone.addEventListener(type, function (event) {
        event.preventDefault();
        if (event.dataTransfer) event.dataTransfer.dropEffect = 'copy';
        view.dropZone.classList.add('dragging');
      });
    });
    view.dropZone.addEventListener('dragleave', function (event) {
      if (!view.dropZone.contains(event.relatedTarget)) view.dropZone.classList.remove('dragging');
    });
    view.dropZone.addEventListener('drop', function (event) {
      event.preventDefault();
      event.stopPropagation();
      view.dropZone.classList.remove('dragging');
      var files = event.dataTransfer ? event.dataTransfer.files : null;
      if (!files || files.length === 0) {
        scans += 1;
        show('error', 'Input error: the drop held no file. Drop an image file.', { error: 'input' });
        return;
      }
      chooseFile(files[0], files.length > 1 ? ' (the first of ' + files.length + ' dropped files)' : '');
    });
  }

  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', start);
  else start();
}());
