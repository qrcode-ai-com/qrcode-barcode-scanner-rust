// The entry of the page: the published WebAssembly package in a module worker, and the pictures of
// this folder. src/page.js does the rest, and never hears where either comes from.
import { name as packageName, version as packageVersion }
  from '@qrcode-ai-com/qrcode-barcode-scanner-wasm/package.json';
import { wasm } from '@qrcode-ai-com/qrcode-barcode-scanner-wasm/build-info.json';
import { startPage } from './page.js';

const byId = (id) => document.getElementById(id);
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

const pictureUrl = (name, small) => `${import.meta.env.BASE_URL}scenes/${name}${small ? '-thumb.webp' : '.jpg'}`;

startPage({
  engine: loadEngine(),
  pictureUrl,
  async openPicture(name) {
    const response = await fetch(pictureUrl(name, false));
    if (!response.ok) throw new Error(`the server answered HTTP ${response.status}`);
    return response.blob();
  },
});
