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
//
// In the repository, script.js is assembled by examples/build-demos.py: examples/codepen/src/engine.js
// around the page that the Vite example examples/web-vite runs too.
(function () {
  'use strict';
  if (window.qrscanCodepenDemo) return;
  window.qrscanCodepenDemo = true;

  const PACKAGE_URL = 'https://cdn.jsdelivr.net/npm/@qrcode-ai-com/qrcode-barcode-scanner-wasm@0.14.1/';
  const LOADER_URL = `${PACKAGE_URL}auto.js`;
  // wasm.sha256 of the package's build-info.json at 0.14.1.
  const WASM_SHA256 = 'b1cac1d54aaa8073a7cb7e69da4ac041a0bacf6602b7df95d45488451fe046a3';
  // The pictures of the gallery, at one commit of the repository: the bytes behind this address
  // never change, and jsDelivr lets a page on another site read them. index.html holds the SHA-256
  // of each picture, and the page scans no other bytes.
  const PICTURES_URL =
    'https://cdn.jsdelivr.net/gh/qrcode-ai-com/qrcode-barcode-scanner-rust@5a2ea7bd652767737b4102880e01f847e4e851a0/docs/assets/scenes/';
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

// shared page

  function start() {
    const pictureUrl = (name, small) => `${PICTURES_URL}${name}${small ? '-thumb.webp' : '.jpg'}`;
    showPackage();
    startPage({
      engine: loadEngine(),
      pictureUrl,
      async openPicture(name) {
        const response = await fetch(pictureUrl(name, false));
        if (!response.ok) throw new Error(`the server answered HTTP ${response.status}`);
        return response.blob();
      },
    });
  }

  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', start);
  else start();
})();
