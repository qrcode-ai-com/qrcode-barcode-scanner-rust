// Cuts a call of the installed scanner in the middle, for the tests of what comes after it: this
// page's witness (startAgainWitness) and crates/qrcode-ai-scanner-wasm/start-again.test.mjs.
//
// No image and no entry of the module cuts a call here. The engine reads the page's clock while it
// scans: a clock that runs a real `unreachable` traps in the middle of the call, as a reader that
// panics does, with the engine's own frames on the stack.

// (module (func (export "stop") unreachable)), built on first use: worker.js counts instances.
const STOP = new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0, 1, 4, 1, 96, 0, 0, 3, 2, 1, 0,
  7, 8, 1, 4, 115, 116, 111, 112, 0, 0, 10, 5, 1, 3, 0, 0, 11]);
let trap;
const makeTrap = () => { trap ??= new WebAssembly.Instance(new WebAssembly.Module(STOP)).exports.stop; };
const unreachable = () => { makeTrap(); trap(); };

/** What `call`, a scan, throws when `stop` cuts it: at the third reading of the clock, once the
 * scan has begun. Throws when the call ends without having been cut. */
export function cut(call, stop = unreachable) {
  let readings = 0;
  performance.now = () => {
    readings += 1;
    if (readings === 3) stop();
    return Object.getPrototypeOf(performance).now.call(performance);
  };
  try { call(); } catch (error) { return error; } finally { delete performance.now; }
  throw new Error(`the call was not cut: it read the clock ${readings} times`);
}

/** Cuts `cuts` calls of `scanner` one after the other, keeps every error, then scans `bytes`. Ends
 * at the first cut that leaves something behind: a module worn out can also loop forever.
 * `instance` returns the exports in use. Runs on a page's main thread and in a worker. */
export async function startAgainWitness({ scanner, instance, bytes, cuts }) {
  const image = new Uint8Array(bytes);
  const white = new Uint8Array(64 * 64 * 4).fill(255);
  const state = () => ({ memory: instance().memory.buffer.byteLength,
    stack: instance().__wbindgen_add_to_stack_pointer(0) });
  const contents = () => scanner.scan(image, { budgetMs: 0 }).detections.map(detection => detection.content.text);
  const fresh = state(), before = contents(), errors = [];
  let after = fresh;
  makeTrap();
  const seen = { given: 0, refused: 0, later: 0, compiled: 0 };
  const originals = Object.getOwnPropertyDescriptors(WebAssembly);
  const compiled = name => (...args) => { seen.compiled += 1; return originals[name].value.apply(WebAssembly, args); };
  WebAssembly.Instance = new Proxy(originals.Instance.value, { construct(target, args) {
    // Chrome before 115 refuses this on a page's main thread for a module of this size.
    try { const given = new target(...args); seen.given += 1; return given; }
    catch (error) { seen.refused += 1; throw error; }
  } });
  WebAssembly.instantiate = (...args) => { seen.later += 1; return originals.instantiate.value.apply(WebAssembly, args); };
  WebAssembly.Module = new Proxy(originals.Module.value, { construct(target, args) {
    seen.compiled += 1; return new target(...args);
  } });
  for (const name of ['compile', 'compileStreaming', 'instantiateStreaming']) WebAssembly[name] = compiled(name);
  try {
    for (let index = 0; index < cuts && after.memory === fresh.memory && after.stack === fresh.stack; index += 1) {
      const refused = seen.refused;
      errors.push(cut(index % 2 === 0 ? () => scanner.scan_image(image, 'full', undefined, undefined, 0)
        : () => scanner.scan_frame(white, 64, 64, 'frame', 0)));
      if (seen.refused > refused) await new Promise(done => { setTimeout(done); });
      after = state();
    }
  } finally { Object.defineProperties(WebAssembly, originals); }
  return { cuts: errors.length, names: [...new Set(errors.map(error => error.name))],
    native: errors.every(error => error instanceof WebAssembly.RuntimeError), fresh, before, after,
    contents: contents(), ...seen };
}
