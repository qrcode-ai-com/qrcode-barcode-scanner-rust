// SPDX-License-Identifier: MIT
// The panel's side of the scanner worker. A scan runs in the engine without pausing, so the only
// way to stop one is to end its worker: stop() does that, and the next call to engine() starts a
// new worker. A worker that could not load or that broke is replaced the same way.

export class StoppedError extends Error {}
export class EngineError extends Error {}

/** One scanner worker: ready resolves when its engine started, stop() ends it at once. */
export function startScanner(createWorker, onLost = () => {}) {
  const worker = createWorker();
  const pending = new Map();
  let nextId = 0;
  let ended = null;

  const end = (error) => {
    if (ended) return;
    ended = error;
    worker.terminate();
    for (const waiting of pending.values()) waiting.reject(error);
    pending.clear();
    onLost();
  };
  worker.onmessage = (event) => {
    const waiting = pending.get(event.data?.id);
    if (!waiting) return;
    pending.delete(event.data.id);
    if (event.data.ok) waiting.resolve(event.data);
    else waiting.reject(new Error(event.data.error));
  };
  worker.onerror = (event) => {
    event.preventDefault?.();
    end(new EngineError(event.message || 'the scanner worker stopped'));
  };

  const call = (message, transfer = []) => new Promise((resolve, reject) => {
    if (ended) return reject(ended);
    nextId += 1;
    pending.set(nextId, { resolve, reject });
    return worker.postMessage({ ...message, id: nextId }, transfer);
  });
  const ready = call({ type: 'init' }).catch((error) => {
    const failure = error instanceof StoppedError ? error : new EngineError(error.message);
    end(failure);
    throw failure;
  });
  ready.catch(() => {});
  return { ready, call, stop: () => end(new StoppedError('the scan was canceled')) };
}

/** engine() gives the running scanner, or starts one when there is none. */
export function scannerSource(createWorker) {
  let scanner = null;
  const engine = () => {
    if (!scanner) {
      const started = startScanner(createWorker, () => { if (scanner === started) scanner = null; });
      scanner = started;
    }
    return scanner;
  };
  return { engine, stop: () => scanner?.stop() };
}
