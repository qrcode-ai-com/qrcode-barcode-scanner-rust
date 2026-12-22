// SPDX-License-Identifier: MIT
// The scanner's state and the Canva calls it makes, apart from React so the unit tests can drive
// it with fake Canva functions. It listens to the image selection, and on a scan it reads the
// selected images' original files through temporary URLs and scans them on this thread: Canva's
// content security policy allows WebAssembly ('wasm-unsafe-eval') but no worker.
import { ImageReadError, readImage } from './image.js';
import { PROFILES, combinedState } from './results.js';

// Each image may take this long before the engine stops and says so. The engine holds the panel's
// thread meanwhile: a click on Cancel is handled as soon as the current image is done.
export const BUDGET_MS = 20000;
// The first images of a larger selection are read.
export const MAX_IMAGES = 5;

const pause = () => new Promise((done) => { setTimeout(done, 30); });

/**
 * `canva` holds `selection` (from @canva/design) and `getTemporaryUrl` (from @canva/asset);
 * `engine` holds `load()` and `scan(bytes, profile, budgetMs)`.
 */
export function createScanner({ canva, engine, fetchImpl = (...args) => fetch(...args) }) {
  let state = {
    phase: 'loading', // loading | ready | scanning | canceled | result | empty | inconclusive | error
    selected: 0,
    sample: false,
    scan: 0,
    profile: null,
    progress: null, // while scanning: { image, total, step }, step being start | download | read
    items: [], // { format, bytes, ms, report, error, dismissed }
    error: null, // { kind, detail }
    engineVersion: null,
  };
  let latest = null;
  let generation = 0;
  let download = null;
  const listeners = new Set();
  const set = (change) => {
    state = { ...state, ...change };
    for (const listener of listeners) listener();
  };

  /** Drop the scan under way, if any: stop its download and ignore whatever it still returns. */
  const drop = () => {
    generation += 1;
    download?.abort();
    download = null;
  };

  const stop = canva.selection.registerOnChange({
    scope: 'image',
    onChange: (event) => {
      latest = event;
      // A same-size replacement is still a new selection. Drop the previous report
      // and ignore any outstanding read, including a failure arriving after a new scan.
      if (state.engineVersion && !(state.sample && event.count === 0)) {
        drop();
        set({
          selected: event.count, sample: false, phase: 'ready', items: [], error: null, profile: null, progress: null,
        });
      } else {
        set({ selected: event.count });
      }
    },
  });

  // Started with the panel. After a failure the next scan tries again.
  let starting = null;
  const start = () => {
    starting ??= (async () => {
      try {
        const version = await engine.load();
        set({ engineVersion: version, ...(state.phase === 'loading' ? { phase: 'ready' } : {}) });
        return true;
      } catch (error) {
        starting = null;
        set({
          phase: 'error', progress: null, items: [], error: { kind: 'engine', detail: String(error?.message ?? error) },
        });
        return false;
      }
    })();
    return starting;
  };
  const loaded = start();

  async function temporaryUrl(ref) {
    try {
      return (await canva.getTemporaryUrl({ type: 'image', ref })).url;
    } catch (error) {
      throw new ImageReadError('selection', String(error?.message ?? error));
    }
  }

  async function readOne(image, profile, current, signal, step) {
    try {
      step('download');
      const url = image.url ?? await temporaryUrl(image.ref);
      if (!current()) return null;
      const { bytes, format } = await readImage(url, fetchImpl, signal);
      if (!current()) return null;
      step('read');
      await pause(); // let the panel paint the progress before the engine holds the thread
      if (!current()) return null;
      const started = Date.now();
      const report = engine.scan(bytes, profile, BUDGET_MS);
      const ms = Date.now() - started;
      await pause(); // a click on Cancel made while the engine worked is handled here
      return { format, bytes: bytes.length, ms, report, error: null, dismissed: false };
    } catch (error) {
      const kind = error instanceof ImageReadError ? error.kind : 'scan';
      const detail = error instanceof ImageReadError ? error.detail : String(error?.message ?? error);
      return { format: null, bytes: null, ms: null, report: null, error: { kind, detail }, dismissed: false };
    }
  }

  async function scan(profile, sampleUrl) {
    if (!PROFILES.includes(profile)) throw new TypeError(`unknown profile ${profile}`);
    drop();
    const id = generation;
    const current = () => generation === id;
    const sample = Boolean(sampleUrl);
    const scanned = { scan: state.scan + 1, profile, sample, items: [] };
    if (!sample && (!latest || state.selected === 0)) {
      set({ ...scanned, phase: 'error', progress: null, error: { kind: 'no-selection' } });
      return;
    }
    let total = sample ? 1 : Math.min(state.selected, MAX_IMAGES);
    const at = (image) => (step) => { if (current()) set({ progress: { image, total, step } }); };
    set({ ...scanned, phase: 'scanning', progress: { image: 1, total, step: 'start' }, error: null });
    if (!(await start()) || !current()) return;
    download = new AbortController();
    const { signal } = download;
    const items = [];
    if (sampleUrl) {
      items.push(await readOne({ url: sampleUrl }, profile, current, signal, at(1)));
      // A new design selection takes precedence over a sample still being decoded.
      if (!current()) return;
    } else {
      let images;
      try {
        const draft = await latest.read();
        if (!current()) return;
        images = draft.contents.slice(0, MAX_IMAGES);
      } catch (error) {
        if (!current()) return;
        set({ phase: 'error', progress: null, error: { kind: 'selection', detail: String(error?.message ?? error) } });
        return;
      }
      if (images.length === 0) {
        set({ phase: 'error', progress: null, error: { kind: 'no-selection' } });
        return;
      }
      total = images.length;
      for (const [index, { ref }] of images.entries()) {
        const item = await readOne({ ref }, profile, current, signal, at(index + 1));
        if (!current()) return;
        items.push(item);
      }
    }
    const phase = combinedState(items);
    download = null;
    set({ phase, items, progress: null, error: phase === 'error' ? items[0].error : null });
  }

  /** Stop the scan under way. What it already read is dropped: a partial result is not a result. */
  function cancel() {
    if (state.phase !== 'scanning') return;
    drop();
    set({ phase: 'canceled', items: [], progress: null, error: null });
  }

  /**
   * Close a message. With an index, the message of that image: the panel keeps a short line in its
   * place. Without one, or once every image of a failed scan is closed, the panel is ready again.
   */
  function dismiss(index) {
    const items = state.items.map((item, at) => (at === index ? { ...item, dismissed: true } : item));
    if (index !== undefined && !(state.phase === 'error' && items.every((item) => item.dismissed))) {
      set({ items });
    } else if (['error', 'inconclusive'].includes(state.phase)) {
      set({ phase: 'ready', items: [], error: null, profile: null });
    }
  }

  return {
    getState: () => state,
    subscribe(listener) {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    scan,
    cancel,
    dismiss,
    loaded,
    dispose() {
      drop();
      if (typeof stop === 'function') stop();
      listeners.clear();
    },
  };
}
