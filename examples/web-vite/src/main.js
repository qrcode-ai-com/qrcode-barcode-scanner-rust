// The entry of the page: the published WebAssembly package in a module worker, the pictures of this
// folder and the texts that pages.js wrote in the page, in its language. src/page.js does the rest,
// and never hears where any of them comes from.
import { name as packageName, version as packageVersion }
  from '@qrcode-ai-com/qrcode-barcode-scanner-wasm/package.json';
import { wasm } from '@qrcode-ai-com/qrcode-barcode-scanner-wasm/build-info.json';
import { startPage } from './page.js';

const byId = (id) => document.getElementById(id);
const words = JSON.parse(byId('texts').textContent);
const { guide, guideLanguage } = byId('texts').dataset;
const worker = new Worker(new URL('./scanner.worker.js', import.meta.url), { type: 'module' });
const pending = new Map(); // request id -> resolve
let lastRequest = 0;

worker.onmessage = ({ data }) => {
  const resolve = pending.get(data.id);
  pending.delete(data.id);
  resolve?.(data);
};
// The worker script itself did not load or run.
worker.onerror = (event) => {
  event.preventDefault();
  const reply = { ok: false, phase: 'load', error: { name: 'WorkerError', code: 'worker_failed',
    message: event.message || words.noWorker, qrs: null } };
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

async function loadEngine() {
  const loaded = await request({ type: 'load' });
  if (!loaded.ok) throw Object.assign(new Error(loaded.error.message), { code: loaded.error.code });
  byId('engine-version').textContent = String(loaded.version);
  return { scan: (bytes, profile) => request({ type: 'scan', bytes, profile }, [bytes]) };
}

byId('package-name').textContent = packageName;
byId('package-version').textContent = packageVersion;
byId('wasm-sha256').textContent = wasm.sha256;

// What is under the scanner and long is folded on a phone, and whole in a wide window.
const wide = window.matchMedia('(min-width: 48rem)');
const unfold = () => {
  for (const part of document.querySelectorAll('details.fold')) part.open = wide.matches;
};
wide.addEventListener('change', unfold);
unfold();

// The film is a picture of this folder until it is pressed. The player of YouTube then takes its place,
// and nothing is asked of YouTube before.
const film = document.querySelector('.film button');
film.addEventListener('click', () => {
  const player = document.createElement('iframe');
  Object.assign(player, { title: film.dataset.title, allow: 'autoplay; encrypted-media; fullscreen; picture-in-picture',
    allowFullscreen: true, referrerPolicy: 'strict-origin-when-cross-origin', src: film.dataset.player });
  film.replaceWith(player);
  player.focus();
});

// Each large picture lies beside its small one, wherever the page is served.
const small = new Map([...document.querySelectorAll('[data-picture]')].map((button) => [button.dataset.picture, button.querySelector('img').src]));
const pictureUrl = (name, isSmall) => (isSmall ? small.get(name) : small.get(name).replace(/-thumb\.webp$/, '.jpg'));

startPage({ engine: loadEngine(), pictureUrl, words, language: document.documentElement.lang, guide: { address: guide, language: guideLanguage } });
