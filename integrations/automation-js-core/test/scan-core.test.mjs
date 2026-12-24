// SPDX-License-Identifier: MIT
// The shared core on the published engine: the acceptance fixture in the three profiles, the
// refusals, the worker that keeps the event loop free, and a process that still exits when idle.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, test } from 'node:test';

const require = createRequire(import.meta.url);
const corePath = new URL('../dist/scan-core.cjs', import.meta.url).pathname;
const core = require(corePath);
const fixture = readFileSync(new URL('../../../fixtures/symbology/mixed-code128-qr.png', import.meta.url));
const white = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAEAAAABACAIAAAAlC+aJAAAAXklEQVR4nO3PMQ0AMAzAsPInvYLYYVWKESTzjhsd8KsBrQGtAa0BrQGtAa0BrQGtAa0BrQGtAa0BrQGtAa0BrQGtAa0BrQGtAa0BrQGtAa0BrQGtAa0BrQGtAa0BbQHKU9LC7/CP1AAAAABJRU5ErkJggg==', 'base64');
const EXPECTED = [['qr_code', 'https://qrc-ai.com/76xMa'], ['code128', 'STOCK-4827']];
/** A report without its timings, which differ from one scan to the next. */
const untimed = ({ trace, ...report }) => ({ ...report, trace: { ...trace, total_ms: 0, stages: trace.stages.map((stage) => ({ ...stage, ms: 0 })) } });

after(() => core.stopScanner());

for (const profile of ['fast', 'frame', 'full']) {
	test(`the mixed fixture returns both codes in ${profile}`, async () => {
		const report = await core.scanImage(fixture, { profile, budgetMs: 0 });
		assert.deepEqual(report.versions, { scanner: '0.14.2', pipeline: 5, score_contract: 6 });
		assert.deepEqual(report.detections.map((d) => [d.symbology, d.content.text]), EXPECTED);
		assert.equal(report.trace.budget_exhausted, false);
		const summary = core.summarize(report);
		assert.deepEqual(summary.texts, EXPECTED.map(([, text]) => text));
		assert.equal(summary.count, 2);
		assert.equal(summary.complete, true);
		assert.equal(Buffer.from(summary.codes[1].raw, 'base64').toString('utf8'), 'STOCK-4827');
		if (profile === 'frame') assert.equal(report.score, null);
		else assert.equal(typeof report.score.value, 'number');
	});
}

test('the default profile is fast', async () => {
	assert.equal(core.DEFAULT_PROFILE, 'fast');
	const byDefault = await core.scanImage(fixture, { budgetMs: 0 });
	assert.equal(typeof byDefault.score.value, 'number', 'the default profile scores, which frame never does');
	assert.deepEqual(untimed(byDefault), untimed(await core.scanImage(fixture, { profile: 'fast', budgetMs: 0 })));
	assert.notDeepEqual(untimed(byDefault), untimed(await core.scanImage(fixture, { profile: 'full', budgetMs: 0 })));
	assert.deepEqual(core.summarize(byDefault).texts, EXPECTED.map(([, text]) => text));
	assert.equal(core.checkInput(fixture).profile, 'fast');
});

// The engine's own budgets cut a first scan before the stage that reads its barcode, so a step left
// on its defaults returned the QR code alone. No limit at all let one image hold the worker for good.
test('a scan that names no budget gets the largest one, and reads both codes on a first scan', async () => {
	assert.equal(core.DEFAULT_BUDGET_MS, 60_000);
	for (const profile of core.PROFILES) assert.deepEqual(core.checkInput(fixture, { profile }), { profile, budgetMs: 60_000 });
	assert.equal(core.checkInput(fixture, { budgetMs: 0 }).budgetMs, 0, 'no limit stays possible, on purpose');
	for (const profile of core.PROFILES) {
		await core.stopScanner();
		const summary = core.summarize(await core.scanImage(fixture, { profile }));
		assert.deepEqual([summary.texts, summary.complete], [EXPECTED.map(([, text]) => text), true], `the first ${profile} scan of a process`);
	}
});

/** The same core next to an engine whose scan never returns for an image that starts with the byte 1. */
function coreOnStuckEngine() {
	const folder = mkdtempSync(join(tmpdir(), 'scan-core-stuck-'));
	const engine = join(folder, 'node_modules', core.ENGINE_PACKAGE);
	mkdirSync(engine, { recursive: true });
	copyFileSync(corePath, join(folder, 'scan-core.cjs'));
	// (module (func (export "f") (loop (br 0)))): stuck inside WebAssembly, as the real engine would be.
	writeFileSync(join(engine, 'qrcode-barcode-scanner_bg.wasm'), Buffer.from('0061736d010000000104016000000302010007050101660000' + '0a0901070003400c000b0b', 'hex'));
	writeFileSync(join(engine, 'package.json'), JSON.stringify({ name: core.ENGINE_PACKAGE, type: 'module', main: 'index.js' }));
	writeFileSync(join(engine, 'index.js'), `let stuck;
		export const version = () => '${core.ENGINE_VERSION}';
		export const initSync = ({ module }) => { stuck = new WebAssembly.Instance(new WebAssembly.Module(module)).exports.f; };
		export const scan_image = (bytes) => {
			if (bytes[0] === 1) stuck();
			return { detections: [], score: null, trace: { budget_exhausted: false }, image: bytes[0] };
		};`);
	return { stuckCore: require(join(folder, 'scan-core.cjs')), remove: () => rmSync(folder, { recursive: true, force: true }) };
}

test('a scan that never returns is ended, and the images behind it are read by a new worker', { timeout: 60_000 }, async () => {
	const { stuckCore, remove } = coreOnStuckEngine();
	try {
		assert.equal((await stuckCore.scanImage(Buffer.from([7]))).image, 7, 'the stand-in engine answers');
		const started = performance.now();
		const stuck = stuckCore.scanImage(Buffer.from([1]), { budgetMs: 100 });
		const behind = [2, 3].map((image) => stuckCore.scanImage(Buffer.from([image]), { budgetMs: 100 }));
		await assert.rejects(stuck, (error) => {
			assert.equal(error.name, 'ScanError');
			assert.equal(error.code, 'QRSCAN_TIMEOUT');
			assert.equal(error.message, 'The scan was still running 10 seconds after its budget of 100 ms, so it was ended. Scan a smaller image.');
			return true;
		});
		const waited = performance.now() - started;
		assert.ok(waited >= 100 + core.GUARD_MARGIN_MS, `ended after ${waited} ms, never before its budget and the margin`);
		// They waited longer than their own budget and margin: the clock of an image starts with its scan.
		assert.deepEqual((await Promise.all(behind)).map((report) => report.image), [2, 3]);
		assert.equal((await stuckCore.scanImage(Buffer.from([4]))).image, 4);
	} finally {
		await stuckCore.stopScanner();
		remove();
	}
});

test('stopping the scanner refuses the scans it still holds, and only those', { timeout: 60_000 }, async () => {
	const { stuckCore, remove } = coreOnStuckEngine();
	try {
		// A budget of 0 has no guard: only the caller ends such a scan.
		const held = [1, 2].map((image) => assert.rejects(stuckCore.scanImage(Buffer.from([image]), { budgetMs: 0 }), { code: 'QRSCAN_ENGINE', message: 'The scanner was stopped before this scan ended' }));
		const stopped = stuckCore.stopScanner();
		const next = stuckCore.scanImage(Buffer.from([5]));
		await Promise.all([...held, stopped]);
		assert.equal((await next).image, 5, 'the end of the old worker does not touch the scan of the new one');
	} finally {
		await stuckCore.stopScanner();
		remove();
	}
});

test('an image without a code is an empty report, not an error', async () => {
	const report = await core.scanImage(white, { profile: 'full' });
	assert.deepEqual(report.detections, []);
	assert.deepEqual(core.summarize(report), { texts: [], codes: [], count: 0, complete: true });
});

test('a scan cut by its time budget is not complete', async () => {
	const report = await core.scanImage(fixture, { profile: 'full', budgetMs: 1 });
	assert.equal(report.trace.budget_exhausted, true);
	const summary = core.summarize(report);
	assert.equal(summary.complete, false);
	assert.equal(summary.warning, 'The time budget ended this scan early, so a code may be missing. Scan a smaller image, or give the scan more time.');
	assert.equal(core.summarize({ ...report, trace: {} }).complete, false, 'a report that does not say is not called complete');
});

test('a corrupt image is refused with the engine code', async () => {
	await assert.rejects(core.scanImage(Buffer.from('garbage')), (error) => {
		assert.equal(error.name, 'ScanError');
		assert.equal(error.code, 'QRS-001');
		assert.match(error.message, /\[QRS-001\]/);
		return true;
	});
});

test('inputs outside the boundary never reach the engine', async () => {
	const refused = async (bytes, options, code) => {
		await assert.rejects(core.scanImage(bytes, options), (error) => error.code === code);
		assert.throws(() => core.checkInput(bytes, options), (error) => error.code === code);
	};
	await refused('image.png', {}, 'QRSCAN_INPUT');
	await refused(Buffer.alloc(0), {}, 'QRSCAN_INPUT');
	await refused(Buffer.alloc(core.LIMITS.inputBytes + 1), {}, 'QRSCAN_INPUT_LIMIT');
	await refused(fixture, { profile: 'slow' }, 'QRSCAN_PROFILE');
	for (const budgetMs of [-1, 1.5, 60_001, Number.NaN]) await refused(fixture, { budgetMs }, 'QRSCAN_BUDGET');
	assert.deepEqual(core.checkInput(fixture, { budgetMs: null }), { profile: 'fast', budgetMs: 60_000 });
});

test('a scan runs off the event loop and leaves the caller buffer intact', async () => {
	const before = Buffer.from(fixture);
	let ticks = 0;
	const timer = setInterval(() => { ticks += 1; }, 5);
	const reports = await Promise.all(['full', 'frame', 'fast'].map((profile) => core.scanImage(fixture, { profile })));
	clearInterval(timer);
	assert.ok(ticks >= 10, `the event loop ran ${ticks} times during three scans`);
	for (const report of reports) assert.deepEqual(core.summarize(report).texts, EXPECTED.map(([, text]) => text));
	assert.deepEqual(fixture, before);
});

test('a stopped worker is replaced by the next scan', async () => {
	await core.stopScanner();
	const report = await core.scanImage(fixture, { profile: 'fast' });
	assert.equal(report.detections.length, 2);
});

test('an idle worker does not keep the process alive', () => {
	// The exit is what is judged: no budget, so a cold, slow runner still finds both codes.
	const script = `const core = require(${JSON.stringify(corePath)});
		core.scanImage(require('node:fs').readFileSync(process.argv[1]), { budgetMs: 0 }).then((r) => console.log(r.detections.length));`;
	const fixturePath = new URL('../../../fixtures/symbology/mixed-code128-qr.png', import.meta.url).pathname;
	const output = execFileSync(process.execPath, ['-e', script, fixturePath], { encoding: 'utf8', timeout: 30_000 });
	assert.equal(output.trim(), '2');
});

test('each copy names the engine its host pins, and the engine is resolved by literal names', () => {
	const source = readFileSync(new URL('../src/scan-core.ts', import.meta.url), 'utf8');
	const manifest = JSON.parse(readFileSync(new URL('../package.json', import.meta.url), 'utf8'));
	assert.equal(manifest.devDependencies[core.ENGINE_PACKAGE], core.ENGINE_VERSION);
	const copies = {
		n8n: 'nodes/QrcodeBarcodeScanner/scanCore.ts', 'node-red': 'nodes/scan-core.js',
		activepieces: 'src/lib/scan-core.ts', zapier: 'lib/scan-core.js',
	};
	for (const [host, copy] of Object.entries(copies)) {
		const hostManifest = JSON.parse(readFileSync(new URL(`../../${host}/package.json`, import.meta.url), 'utf8'));
		const pin = hostManifest.dependencies[core.ENGINE_PACKAGE];
		assert.match(pin, /^\d+\.\d+\.\d+$/, `${host} pins the engine to an exact version`);
		const named = readFileSync(new URL(`../../${host}/${copy}`, import.meta.url), 'utf8').match(/ENGINE_VERSION = '([^']+)'/)[1];
		assert.equal(named, pin, `${host}: its copy names the engine it pins`);
	}
	// A bundler only keeps a dependency it can see: both names are string literals.
	const resolved = [...source.matchAll(/require\.resolve\('([^']+)'\)/g)].map((match) => match[1]);
	assert.deepEqual(resolved, [core.ENGINE_PACKAGE, `${core.ENGINE_PACKAGE}/qrcode-barcode-scanner_bg.wasm`]);
});
