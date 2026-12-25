// SPDX-License-Identifier: MIT
// Generated from integrations/automation-js-core/src/scan-core.ts by integrations/automation-js-core/sync.mjs.
// Do not edit integrations/node-red/nodes/scan-core.js: change the source, then run the sync.
'use strict';
Object.defineProperty(exports, "__esModule", { value: true });
exports.ScanError = exports.GUARD_MARGIN_MS = exports.DEFAULT_BUDGET_MS = exports.LIMITS = exports.CUT_WARNING = exports.DEFAULT_PROFILE = exports.PROFILES = exports.ENGINE_VERSION = exports.ENGINE_PACKAGE = void 0;
exports.checkInput = checkInput;
exports.scanImage = scanImage;
exports.summarize = summarize;
exports.stopScanner = stopScanner;
/**
 * Shared scan core of the JavaScript automation hosts: n8n, Node-RED and Activepieces.
 *
 * It runs the published WebAssembly engine in one worker thread per host process. A scan never
 * blocks the host's event loop, and the ESM-only engine is loaded by a real dynamic import even
 * when the host compiles its nodes to CommonJS. The engine is resolved from the host package's own
 * dependencies: nothing is downloaded at run time and no network call is made.
 *
 * Edit only integrations/automation-js-core/src/scan-core.ts. The copies under the host folders are
 * written by integrations/automation-js-core/sync.mjs and checked by its --check mode.
 */
const node_worker_threads_1 = require("node:worker_threads");
/** The engine package every host depends on, pinned to an exact version. */
exports.ENGINE_PACKAGE = '@qrcode-ai-com/qrcode-barcode-scanner-wasm';
exports.ENGINE_VERSION = '0.14.2';
/** The engine profiles. `fast` is the default, `frame` decodes without scoring. */
exports.PROFILES = ['frame', 'fast', 'full'];
// An image scanned with no profile runs fast: every code, and a reduced QR score.
exports.DEFAULT_PROFILE = 'fast';
/** What a person reads when the time budget ended a scan early. */
exports.CUT_WARNING = 'The time budget ended this scan early, so a code may be missing. Scan a smaller image, or give the scan more time.';
/** The same input boundary as the MCP adapter: bytes, pixels per side, pixels in all. */
exports.LIMITS = Object.freeze({
    inputBytes: 8 * 1024 * 1024,
    dimension: 4096,
    pixels: 16_000_000,
    budgetMs: 60_000,
});
// The engine's own budgets (80, 800 and 4000 ms) suit a camera or a page someone is waiting for. A host
// step reads one image once, often as the first scan of a cold process, and those budgets cut it before
// the stage that reads a barcode. Hosts also read images from strangers in one shared worker, so a scan
// always has an end: the largest budget, unless the caller passes another one, or 0 for none.
exports.DEFAULT_BUDGET_MS = exports.LIMITS.budgetMs;
// The engine looks at its budget between two units of work, never inside one. A scan still running this
// long after its budget is taken for stuck: its worker is ended, and the next image gets a new one.
exports.GUARD_MARGIN_MS = 10_000;
/** A refused input or a failed scan. `code` is `QRS-xxx` from the engine or `QRSCAN_*` here. */
class ScanError extends Error {
    code;
    constructor(code, message) {
        super(message);
        this.name = 'ScanError';
        this.code = code;
    }
}
exports.ScanError = ScanError;
// The worker is CommonJS evaluated from this string, so no file path has to survive a host's
// compiler or bundler, and its dynamic import() stays a real import.
const WORKER_SOURCE = `
'use strict';
const { parentPort, workerData } = require('node:worker_threads');
const { readFileSync } = require('node:fs');
const { pathToFileURL } = require('node:url');
const ready = import(pathToFileURL(workerData.entry).href).then((engine) => {
	engine.initSync({ module: readFileSync(workerData.wasm) });
	if (engine.version() !== workerData.version) {
		throw new Error('Scanner ' + workerData.version + ' is required, found ' + engine.version() + ' [QRSCAN_ENGINE_VERSION]');
	}
	return engine;
});
parentPort.on('message', async (job) => {
	try {
		const engine = await ready;
		parentPort.postMessage({ id: job.id, started: true });
		const report = engine.scan_image(job.bytes, job.profile, job.dimension, job.pixels, job.budgetMs);
		parentPort.postMessage({ id: job.id, report });
	} catch (error) {
		parentPort.postMessage({ id: job.id, error: String((error && error.message) || error) });
	}
});
`;
// The worker holds one image at a time and the others wait here, so each image has its own clock and
// ending a stuck worker loses no other scan.
let worker;
let running;
const waiting = [];
let nextId = 0;
/** Turn an engine or worker message into a ScanError, without control characters. */
function engineError(message) {
    const code = /\[(QRS-\d{3}|QRSCAN_[A-Z_]+)\]/.exec(message)?.[1] ?? 'QRSCAN_ENGINE';
    return new ScanError(code, message.replace(/\p{Cc}/gu, ' ').slice(0, 300));
}
/** Free the worker from its image, answer that image, and give the worker the next one. */
function settle(answer) {
    const job = running;
    if (!job)
        return;
    clearTimeout(job.guard);
    running = undefined;
    answer(job);
    runNext();
}
/** Start, or start again, the clock of the running image. */
function guard(job) {
    clearTimeout(job.guard);
    if (job.budgetMs === 0)
        return;
    job.guard = setTimeout(() => {
        const stuck = worker;
        worker = undefined;
        void stuck?.terminate();
        settle(() => job.reject(new ScanError('QRSCAN_TIMEOUT', `The scan was still running ${exports.GUARD_MARGIN_MS / 1000} seconds after its budget of ${job.budgetMs} ms, so it was ended. Scan a smaller image.`)));
    }, job.budgetMs + exports.GUARD_MARGIN_MS);
}
function runNext() {
    while (!running && waiting.length > 0) {
        const job = waiting.shift();
        try {
            worker ??= startWorker();
        }
        catch (error) {
            job.reject(error);
            continue;
        }
        running = job;
        worker.ref();
        guard(job);
        const { id, bytes, profile, budgetMs } = job;
        worker.postMessage({ id, bytes, profile, budgetMs, dimension: exports.LIMITS.dimension, pixels: exports.LIMITS.pixels }, [
            bytes.buffer,
        ]);
    }
    // An idle worker does not keep the host process alive.
    if (!running)
        worker?.unref();
}
function startWorker() {
    let entry;
    let wasm;
    try {
        // Literal names, so a bundler (the Activepieces build) sees the dependency and keeps it
        // external, and the package manager installs it next to the host package.
        entry = require.resolve('@qrcode-ai-com/qrcode-barcode-scanner-wasm');
        wasm = require.resolve('@qrcode-ai-com/qrcode-barcode-scanner-wasm/qrcode-barcode-scanner_bg.wasm');
    }
    catch {
        throw new ScanError('QRSCAN_ENGINE_MISSING', `${exports.ENGINE_PACKAGE}@${exports.ENGINE_VERSION} is not installed next to this package`);
    }
    const started = new node_worker_threads_1.Worker(WORKER_SOURCE, {
        eval: true,
        workerData: { entry, wasm, version: exports.ENGINE_VERSION },
    });
    started.on('message', (message) => {
        if (worker !== started || running?.id !== message.id)
            return;
        // The engine is loaded: the time this took is not the image's.
        if (message.started)
            guard(running);
        else if (message.error !== undefined)
            settle((job) => job.reject(engineError(message.error)));
        else
            settle((job) => job.resolve(message.report));
    });
    const lost = (reason) => {
        if (worker !== started)
            return;
        worker = undefined;
        settle((job) => job.reject(new ScanError('QRSCAN_ENGINE', `The scanner worker stopped: ${reason}`)));
    };
    started.on('error', (error) => lost(error.message));
    started.on('exit', (code) => lost(`exit code ${code}`));
    return started;
}
/** Check the bytes and options before anything reaches the engine. */
function checkInput(bytes, options = {}) {
    if (!(bytes instanceof Uint8Array)) {
        throw new ScanError('QRSCAN_INPUT', 'The image must be a Buffer or a Uint8Array of encoded image bytes');
    }
    if (bytes.byteLength === 0)
        throw new ScanError('QRSCAN_INPUT', 'The image is empty');
    if (bytes.byteLength > exports.LIMITS.inputBytes) {
        throw new ScanError('QRSCAN_INPUT_LIMIT', `The image exceeds ${exports.LIMITS.inputBytes} bytes`);
    }
    const profile = (options.profile ?? exports.DEFAULT_PROFILE);
    if (!exports.PROFILES.includes(profile)) {
        throw new ScanError('QRSCAN_PROFILE', `The profile must be one of ${exports.PROFILES.join(', ')}`);
    }
    const budgetMs = options.budgetMs ?? exports.DEFAULT_BUDGET_MS;
    if (!(Number.isInteger(budgetMs) && budgetMs >= 0 && budgetMs <= exports.LIMITS.budgetMs)) {
        throw new ScanError('QRSCAN_BUDGET', `The budget must be a whole number of milliseconds from 0 to ${exports.LIMITS.budgetMs}`);
    }
    return { profile, budgetMs };
}
/**
 * Scan encoded image bytes (PNG, JPEG, WebP or GIF) and resolve with the engine's unchanged report.
 * No code found is a report with empty detections, never an error.
 */
function scanImage(bytes, options = {}) {
    let checked;
    try {
        checked = checkInput(bytes, options);
    }
    catch (error) {
        return Promise.reject(error);
    }
    // A copy is transferred, so the caller's buffer, often a slice of a shared pool, stays intact.
    const copy = new Uint8Array(bytes.byteLength);
    copy.set(bytes);
    return new Promise((resolve, reject) => {
        waiting.push({ id: ++nextId, bytes: copy, ...checked, resolve, reject });
        runNext();
    });
}
/** The decoded codes of a report, in report order, with their exact bytes. */
function summarize(report) {
    const codes = report.detections.map((detection) => ({
        symbology: detection.symbology,
        text: detection.content.text,
        raw: detection.content.raw,
        charset: detection.content.charset,
        payload: detection.payload,
    }));
    // Only an explicit false means the whole scan ran.
    const complete = report.trace.budget_exhausted === false;
    return { texts: codes.map((code) => code.text), codes, count: codes.length, complete, ...(complete ? {} : { warning: exports.CUT_WARNING }) };
}
/** Stop the shared worker and refuse the scans it still held. A later scan starts a new one. */
async function stopScanner() {
    const active = worker;
    worker = undefined;
    const stopped = waiting.splice(0);
    if (running)
        stopped.unshift(running);
    running = undefined;
    for (const job of stopped) {
        clearTimeout(job.guard);
        job.reject(new ScanError('QRSCAN_ENGINE', 'The scanner was stopped before this scan ended'));
    }
    if (active)
        await active.terminate();
}
