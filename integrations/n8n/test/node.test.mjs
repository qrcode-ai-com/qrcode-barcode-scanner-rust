// SPDX-License-Identifier: MIT
// The built node (dist/) driven through the IExecuteFunctions surface n8n gives a programmatic node:
// the acceptance fixture in the three profiles and with the default one, both output modes, empty
// and corrupt images, continue-on-fail, and the workflow template's use of the node's parameters.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { after, test } from 'node:test';

const require = createRequire(import.meta.url);
const { NodeOperationError, executeFilter } = require('n8n-workflow');
const { QrcodeBarcodeScanner } = require('../dist/nodes/QrcodeBarcodeScanner/QrcodeBarcodeScanner.node.js');
const scanCore = require('../dist/nodes/QrcodeBarcodeScanner/scanCore.js');
const manifest = JSON.parse(readFileSync(new URL('../package.json', import.meta.url), 'utf8'));
const fixture = readFileSync(new URL('../../../fixtures/symbology/mixed-code128-qr.png', import.meta.url));
const white = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAEAAAABACAIAAAAlC+aJAAAAXklEQVR4nO3PMQ0AMAzAsPInvYLYYVWKESTzjhsd8KsBrQGtAa0BrQGtAa0BrQGtAa0BrQGtAa0BrQGtAa0BrQGtAa0BrQGtAa0BrQGtAa0BrQGtAa0BrQGtAa0BbQHKU9LC7/CP1AAAAABJRU5ErkJggg==', 'base64');
const EXPECTED = ['https://qrc-ai.com/76xMa', 'STOCK-4827'];
/** A report without its timings, which differ from one scan to the next. */
const untimed = ({ trace, ...report }) => ({ ...report, trace: { ...trace, total_ms: 0, stages: trace.stages.map((stage) => ({ ...stage, ms: 0 })) } });

after(() => scanCore.stopScanner());

const binary = (bytes, fileName = 'label.png') => ({ data: { data: bytes.toString('base64'), mimeType: 'image/png', fileName } });

/**
 * The subset of IExecuteFunctions the node calls, with n8n's own error for a missing binary field. A
 * parameter the workflow does not set gets the default the node declares, as n8n gives it.
 */
function context(items, parameters, { continueOnFail = false } = {}) {
	const node = { id: 'scan', name: 'QR Code & Barcode Scanner', type: `${manifest.name}.qrcodeBarcodeScanner`, typeVersion: 1, position: [0, 0], parameters };
	const defaults = Object.fromEntries(new QrcodeBarcodeScanner().description.properties.map(({ name, default: value }) => [name, value]));
	return {
		getInputData: () => items,
		getNode: () => node,
		continueOnFail: () => continueOnFail,
		getNodeParameter: (name, index, fallback) => {
			assert.ok(Number.isInteger(index) && index >= 0 && index < items.length, `parameter ${name} read for item ${index}`);
			const value = typeof parameters === 'function' ? parameters(index)[name] : parameters[name];
			return value ?? defaults[name] ?? fallback;
		},
		helpers: {
			assertBinaryData: (index, field) => {
				const data = items[index].binary?.[field];
				if (!data) throw new NodeOperationError(node, `This operation expects the node's input data to contain a binary file '${field}', but none was found [item ${index}]`);
				return data;
			},
			// Default binary mode keeps base64 in the item; the filesystem mode keeps an id. The node only uses this helper.
			getBinaryDataBuffer: async (index, field) => Buffer.from(items[index].binary[field].data, 'base64'),
		},
	};
}

const run = (items, parameters, options) => new QrcodeBarcodeScanner().execute.call(context(items, parameters, options));

test('the package is a loadable community node', () => {
	assert.match(manifest.name, /^@qrcode-ai-com\/n8n-nodes-/);
	assert.ok(manifest.keywords.includes('n8n-community-node-package'));
	assert.deepEqual(manifest.n8n.credentials, []);
	assert.equal(new QrcodeBarcodeScanner().description.usableAsTool, true);
	assert.deepEqual(manifest.n8n.nodes, ['dist/nodes/QrcodeBarcodeScanner/QrcodeBarcodeScanner.node.js']);
	assert.equal(manifest.dependencies['@qrcode-ai-com/qrcode-barcode-scanner-wasm'], scanCore.ENGINE_VERSION);
	const codex = JSON.parse(readFileSync(new URL('../dist/nodes/QrcodeBarcodeScanner/QrcodeBarcodeScanner.node.json', import.meta.url), 'utf8'));
	const { description } = new QrcodeBarcodeScanner();
	assert.equal(codex.node, `${manifest.name}.${description.name}`);
	for (const icon of Object.values(description.icon)) {
		assert.ok(readFileSync(new URL(`../dist/nodes/QrcodeBarcodeScanner/${icon.slice(5)}`, import.meta.url), 'utf8').startsWith('<svg'));
	}
});

for (const profile of ['fast', 'frame', 'full']) {
	test(`one item per image returns both codes in ${profile}`, async () => {
		const items = [{ json: { order: 7 }, binary: binary(fixture) }];
		// Unbounded, so a loaded machine cannot cut the score: the engine's own test rule.
		const [output] = await run(items, { profile, options: { budgetMs: 0 } });
		assert.equal(output.length, 1);
		const [item] = output;
		assert.deepEqual(item.json.texts, EXPECTED);
		assert.deepEqual(item.json.codes.map((code) => code.symbology), ['qr_code', 'code128']);
		assert.equal(item.json.count, 2);
		assert.equal(item.json.complete, true);
		assert.equal(item.json.profile, profile);
		assert.equal(item.json.engine, '0.14.0');
		assert.deepEqual(item.json.image, { fileName: 'label.png', mimeType: 'image/png', field: 'data' });
		assert.equal(item.json.report.versions.scanner, '0.14.0');
		assert.equal(item.json.report.trace.budget_exhausted, false);
		assert.equal(item.json.report.score === null, profile === 'frame');
		assert.equal(item.binary, items[0].binary, 'the image stays on the item');
		assert.deepEqual(item.pairedItem, { item: 0 });
	});
}

test('the default profile is fast', async () => {
	const { description } = new QrcodeBarcodeScanner();
	const profile = description.properties.find((property) => property.name === 'profile');
	assert.equal(profile.default, 'fast');
	assert.equal(profile.default, scanCore.DEFAULT_PROFILE);
	assert.deepEqual(profile.options.map((option) => option.value), ['fast', 'frame', 'full']);
	assert.match(profile.options[0].description, /^The default\. /);
	const [[byDefault]] = await run([{ json: {}, binary: binary(fixture) }], { options: { budgetMs: 0 } });
	const [[fast]] = await run([{ json: {}, binary: binary(fixture) }], { profile: 'fast', options: { budgetMs: 0 } });
	assert.equal(byDefault.json.profile, 'fast');
	assert.deepEqual(byDefault.json.texts, EXPECTED);
	assert.equal(typeof byDefault.json.report.score.value, 'number', 'the default profile scores, which frame never does');
	assert.deepEqual(untimed(byDefault.json.report), untimed(fast.json.report), 'a node with no profile runs the fast profile');
});

test('the first scan of a node left on its defaults reads both codes', async () => {
	// The option shows the limit that already applies, so adding it does not remove that limit.
	const options = new QrcodeBarcodeScanner().description.properties.find(({ name }) => name === 'options').options;
	assert.equal(options.find(({ name }) => name === 'budgetMs').default, scanCore.DEFAULT_BUDGET_MS);
	await scanCore.stopScanner();
	const [[item]] = await run([{ json: {}, binary: binary(fixture) }], {});
	assert.deepEqual([item.json.profile, item.json.texts, item.json.complete], ['fast', EXPECTED, true]);
	assert.equal('warning' in item.json, false);
});

test('a scan cut by its time budget never looks complete', async () => {
	const warning = 'The time budget ended this scan early, so a code may be missing. Scan a smaller image, or give the scan more time.';
	const items = [{ json: {}, binary: binary(fixture) }];
	const hints = [];
	const cut = context(items, { profile: 'full', options: { budgetMs: 1 } });
	cut.addExecutionHints = (...added) => hints.push(...added);
	const [[item]] = await new QrcodeBarcodeScanner().execute.call(cut);
	assert.deepEqual([item.json.complete, item.json.warning], [false, warning]);
	assert.deepEqual(hints, [{ message: `Image 1: ${warning}`, type: 'warning', location: 'outputPane' }]);
	// One item per code: the items that exist say so, and an image without one is an error. This
	// picture takes most of a second and holds no readable code; a blank one can end within 1 ms.
	const slow = readFileSync(new URL('../../../fixtures/degraded/FAIL_1491ms_0_584c998c.png', import.meta.url));
	const perCode = run([{ json: {}, binary: binary(slow) }], { profile: 'full', output: 'code', options: { budgetMs: 1 } });
	await assert.rejects(perCode, (error) => error instanceof NodeOperationError && error.message === `${warning} [QRSCAN_BUDGET_REACHED]`);
	const [codes] = await run(items, { output: 'code' });
	assert.deepEqual(codes.map(({ json }) => [json.text, json.complete]), EXPECTED.map((text) => [text, true]));
});

test('one item per code, with its exact bytes', async () => {
	const [output] = await run([{ json: {}, binary: binary(fixture) }], { output: 'code', profile: 'full' });
	assert.deepEqual(output.map((item) => [item.json.index, item.json.symbology, item.json.text]), [[0, 'qr_code', EXPECTED[0]], [1, 'code128', EXPECTED[1]]]);
	assert.equal(Buffer.from(output[1].json.raw, 'base64').toString('utf8'), 'STOCK-4827');
	assert.deepEqual(output.map((item) => item.pairedItem), [{ item: 0 }, { item: 0 }]);
});

test('an image without a code is a normal result', async () => {
	const [perImage] = await run([{ json: {}, binary: binary(white) }], {});
	assert.deepEqual([perImage[0].json.texts, perImage[0].json.count], [[], 0]);
	const [perCode] = await run([{ json: {}, binary: binary(white) }], { output: 'code' });
	assert.deepEqual(perCode, []);
});

test('several items keep their pairing, a custom field and a budget', async () => {
	const items = [fixture, white, fixture].map((bytes, index) => ({ json: { index }, binary: { photo: binary(bytes, `${index}.png`).data } }));
	const [output] = await run(items, { binaryPropertyName: 'photo', options: { budgetMs: 0, includeReport: false } });
	assert.deepEqual(output.map((item) => [item.pairedItem.item, item.json.count, 'report' in item.json]), [[0, 2, false], [1, 0, false], [2, 2, false]]);
});

test('a corrupt image stops the node with the engine code, or becomes an error item', async () => {
	const items = [{ json: {}, binary: binary(Buffer.from('not an image')) }];
	await assert.rejects(run(items, {}), (error) => {
		assert.ok(error instanceof NodeOperationError);
		assert.match(error.message, /\[QRS-001\]/);
		assert.equal(error.description, 'Scanner error QRS-001');
		return true;
	});
	// Unbounded, so a loaded machine cannot cut the scan of the good item: this checks behaviour, not speed.
	const [output] = await run([...items, { json: {}, binary: binary(fixture) }], { options: { budgetMs: 0 } }, { continueOnFail: true });
	// The json n8n gives an error item, and the item's own error, which n8n reads to send it to the
	// error output.
	assert.deepEqual(Object.keys(output[0].json), ['error']);
	assert.match(output[0].json.error, /\[QRS-001\]$/);
	assert.ok(output[0].error instanceof NodeOperationError);
	assert.equal(output[0].error.message, output[0].json.error);
	assert.equal(output[0].error.description, 'Scanner error QRS-001');
	assert.equal(output[1].error, undefined);
	assert.deepEqual(output[1].json.texts, EXPECTED);
});

test('a missing binary field and a refused profile are node errors', async () => {
	await assert.rejects(run([{ json: {} }], {}), (error) => error instanceof NodeOperationError && /binary file 'data'/.test(error.message));
	await assert.rejects(run([{ json: {}, binary: binary(fixture) }], { profile: 'slow' }), /profile must be one of/);
});

test('the workflow template uses only real node parameters', () => {
	const template = JSON.parse(readFileSync(new URL('../template/qr-barcode-label-check.json', import.meta.url), 'utf8'));
	const { description } = new QrcodeBarcodeScanner();
	const known = new Set(description.properties.map((property) => property.name));
	const scanners = template.nodes.filter((node) => node.type === `${manifest.name}.${description.name}`);
	assert.equal(scanners.length, 1);
	for (const name of Object.keys(scanners[0].parameters)) assert.ok(known.has(name), `template parameter ${name}`);
	assert.ok(description.version.includes(scanners[0].typeVersion));
	const names = new Set(template.nodes.map((node) => node.name));
	assert.equal(names.size, template.nodes.length, 'node names are unique');
	for (const [from, outputs] of Object.entries(template.connections)) {
		assert.ok(names.has(from), `connection from ${from}`);
		for (const link of outputs.main.flat()) assert.ok(names.has(link.node), `connection to ${link.node}`);
	}
	const text = JSON.stringify(template);
	assert.doesNotMatch(text, /"credentials"|"pinData"|"webhookId"|\/Users\//, 'no credential, pinned data, webhook id or local path');
});

test('the template and its texts name the node version this package carries', () => {
	const template = JSON.parse(readFileSync(new URL('../template/qr-barcode-label-check.json', import.meta.url), 'utf8'));
	const overview = template.nodes.find((node) => node.name === 'Overview').parameters.content;
	const pinned = `\`${manifest.name}\` ${manifest.version}`;
	assert.ok(overview.includes(pinned), `the overview note names ${pinned}`);
	for (const name of ['README.md', 'LISTING.md']) {
		const text = readFileSync(new URL(`../template/${name}`, import.meta.url), 'utf8');
		const named = [...text.matchAll(/n8n-nodes-qrcode-barcode-scanner`? (\d+\.\d+\.\d+)/g)].map((match) => match[1]);
		assert.ok(named.length > 0, `${name} names the node version`);
		assert.deepEqual([...new Set(named)], [manifest.version], `${name} names only node ${manifest.version}`);
	}
});

test('the template routes a scan to the branch its result calls for', () => {
	const template = JSON.parse(readFileSync(new URL('../template/qr-barcode-label-check.json', import.meta.url), 'utf8'));
	const router = template.nodes.find((node) => node.type === 'n8n-nodes-base.switch');
	const [noCode, expected] = router.parameters.rules.values.map((rule) => rule.conditions);
	// The expressions resolved as n8n would, then judged by n8n's own filter.
	const judge = (conditions, left, right) => executeFilter({ ...conditions,
		conditions: conditions.conditions.map((condition) => ({ ...condition, leftValue: left, rightValue: right })) }, { itemIndex: 0 });
	assert.equal(judge(noCode, 0, 0), true);
	assert.equal(judge(noCode, 2, 0), false);
	assert.equal(judge(expected, EXPECTED, 'STOCK-4827'), true);
	assert.equal(judge(expected, ['STOCK-0001'], 'STOCK-4827'), false);
	assert.equal(router.parameters.options.fallbackOutput, 'extra');
	assert.equal(template.connections[router.name].main.length, 3, 'no code, expected value, wrong value');
	const scanner = template.nodes.find((node) => node.type.endsWith('.qrcodeBarcodeScanner'));
	assert.equal(scanner.onError, 'continueErrorOutput');
	// It reads files its owner names, so it has no limit: a scan cut on a busy machine would drop the barcode
	// and report a good label as a wrong value.
	assert.equal(scanner.parameters.options.budgetMs, 0);
	assert.equal(template.connections[scanner.name].main.length, 2, 'results and the error output');
});

test('the built-in-nodes template judges a report by its content, never by its engine version', async () => {
	const source = readFileSync(new URL('../template/built-in-nodes/qr-barcode-label-check.json', import.meta.url), 'utf8');
	const template = JSON.parse(source);
	assert.ok(template.nodes.every((node) => node.type.startsWith('n8n-nodes-base.')), 'built-in nodes only');
	assert.doesNotMatch(source, /"credentials"|"pinData"|"webhookId"|\/Users\//);
	const listing = readFileSync(new URL('../template/built-in-nodes/LISTING.md', import.meta.url), 'utf8');
	assert.ok(listing.includes(createHash('sha256').update(source).digest('hex')), 'LISTING.md names this exact file');
	const check = template.nodes.find((node) => node.name === 'Check scan report').parameters.assignments.assignments;
	const state = check.find((row) => row.name === 'state').value.match(/^=\{\{ ([\s\S]*) \}\}$/)[1];
	const judge = ($json, expectedText = 'STOCK-4827') => new Function('$json', '$', `return ${state};`)($json, () => ({ first: () => ({ json: { expectedText } }) }));
	const report = await scanCore.scanImage(fixture, { profile: 'full', budgetMs: 0 });
	const answer = (change = {}) => ({ statusCode: 200, body: { ...structuredClone(report), ...change } });
	assert.equal(report.versions.scanner, '0.14.0');
	assert.equal(judge(answer()), 'complete');
	assert.equal(judge(answer({ versions: { ...report.versions, scanner: '0.15.0' } })), 'complete', 'a later engine with the same report');
	assert.equal(judge(answer({ versions: undefined })), 'review');
	assert.equal(judge(answer({ detections: [{ text: 'STOCK-4827' }] })), 'review', 'another shape of detection');
	assert.equal(judge(answer(await scanCore.scanImage(fixture, { profile: 'full', budgetMs: 1 }))), 'review', 'a cut scan');
	assert.equal(judge(answer({ trace: { ...report.trace, budget_exhausted: undefined } })), 'review', 'a report that does not say it is complete');
	assert.equal(judge(answer(), ''), 'review', 'no expected value');
	assert.equal(judge({ statusCode: 422, body: { error: { code: 'QRS-001' } } }), 'unreadable');
	assert.equal(judge({ statusCode: 503, body: { error: { code: 'QRSHTTP_BUSY' } } }), 'review');
	assert.equal(judge({ error: { message: 'connect ECONNREFUSED 127.0.0.1:8080' } }), 'review', 'the service is stopped');
});

test('the workflow of the README is one the editor can paste, and its result is this node\'s', async () => {
	const readme = readFileSync(new URL('../README.md', import.meta.url), 'utf8');
	const section = readme.slice(readme.indexOf('## Try it with a known result'));
	const [workflow, result] = [...section.matchAll(/```json\n([\s\S]*?)```/g)].map((match) => JSON.parse(match[1]));
	const scan = workflow.nodes.at(-1);
	assert.equal(scan.type, `${manifest.name}.${new QrcodeBarcodeScanner().description.name}`);
	for (const [from, outputs] of Object.entries(workflow.connections)) {
		assert.ok(workflow.nodes.some((node) => node.name === from));
		for (const link of outputs.main.flat()) assert.ok(workflow.nodes.some((node) => node.name === link.node));
	}
	const { options } = scan.parameters;
	const [[item]] = await run([{ json: {}, binary: binary(fixture, 'mixed-code128-qr.png') }], { options: { ...options, budgetMs: 0 } });
	assert.deepEqual(item.json, result);
});
