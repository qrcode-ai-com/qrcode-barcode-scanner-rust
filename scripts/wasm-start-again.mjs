// After a call that was cut, the browser module starts again on a fresh instance.
//
// A WebAssembly module aborts on a panic and unwinds nothing: a call that a trap or an exception
// cuts leaves its stack and its memory taken, and the calls after it have less of both.
// scripts/patch-wasm-pkg.mjs passes the JavaScript that wasm-bindgen wrote through withRestart(),
// so every entry of the package has the restart, the bare module included.
//
// Each export lowers the stack pointer when it starts and gives it back when it ends, a refusal
// ([QRS-xxx]) included. A lower pointer at the end is therefore a cut call, whatever was thrown.
// A trap while an argument is copied in, when memory runs out for instance, moves no pointer: its
// error, a WebAssembly.RuntimeError, tells it. The caller receives the error as it was thrown.
//
// wasm-bindgen 0.2.130 can replace an instance itself, and neither way fits:
// handler::schedule_reinit() is called from Rust, where a panic can be seen and a trap cannot, and
// wasm-pack 0.15.1 cannot pass --experimental-reset-state-function on, which leaves the caller to
// see the cut. Both ask for the instance at once, which Chrome refused before version 115 on a
// page's main thread for a module over 4 KB.

const ENTRY = `    try {
        const retptr = wasm.__wbindgen_add_to_stack_pointer(-16) >>> 0;
`;
const EXIT = `    } finally {
        wasm.__wbindgen_add_to_stack_pointer(16);
`;
// What startAgain() uses of the generated file, each line expected once.
const USED = ['let wasmModule, wasmInstance, wasm;', 'function __wbg_get_imports() {',
  'function __wbg_finalize_init(instance, module) {', '    wasmModule = module;', '    cachedDataViewMemory0 = null;\n',
  '    cachedUint8ArrayMemory0 = null;\n', '    wasm.__wbindgen_start();'];

const ENTRY_WITH_RESTART = `    let cut;
    const stackAtStart = wasm.__wbindgen_add_to_stack_pointer(0);
${ENTRY}`;
const EXIT_WITH_RESTART = `    } catch (error) {
        cut = error;
        throw error;
    } finally {
        if (wasm.__wbindgen_add_to_stack_pointer(16) !== stackAtStart
            || cut instanceof WebAssembly.RuntimeError) startAgain(cut);
`;
const START_AGAIN = `
// Added to the generated file by scripts/wasm-start-again.mjs. The call that just ended was cut: its
// stack and its memory are still taken. The next calls run on a fresh instance of the module that
// is already compiled, so nothing is fetched or compiled again.
function startAgain(error) {
    const module = wasmModule;
    const start = (instance) => { __wbg_finalize_init(instance, module); };
    try {
        // V8 writes the text of a stack trace when it is first read. Until then the error holds
        // the old instance with its memory, for as long as the page keeps the error.
        if (error instanceof Error) String(error.stack);
        start(new WebAssembly.Instance(module, __wbg_get_imports()));
    } catch {
        // Chrome before 115 gives a page's main thread no instance of this size at once, only a
        // moment later. Until then the calls run on the old one.
        WebAssembly.instantiate(module, __wbg_get_imports()).then(start).catch(() => {});
    }
}
`;

const count = (text, part) => text.split(part).length - 1;

/** The generated JavaScript with the restart added; a file that already has it comes back as it is.
 * Throws when the file is not in the shape read above: a wasm-bindgen that writes it differently
 * has to be read again, never shipped without the restart. */
export function withRestart(glue) {
  if (count(glue, START_AGAIN) === 1) return glue;
  const exported = (glue.match(/^export function /gm) ?? []).length;
  const wanted = [['the start of an export', ENTRY, exported], ['the end of an export', EXIT, exported],
    ...USED.map((line) => [`the line "${line.trim()}"`, line, 1])];
  for (const [what, part, expected] of wanted) {
    const found = count(glue, part);
    if (expected === 0 || found !== expected) {
      throw new Error(`the JavaScript wasm-bindgen wrote holds ${what} ${found} times, not ${expected || 'once per export'}: ` +
        'read what it writes now and update scripts/wasm-start-again.mjs');
    }
  }
  return glue.replaceAll(ENTRY, () => ENTRY_WITH_RESTART).replaceAll(EXIT, () => EXIT_WITH_RESTART) + START_AGAIN;
}
