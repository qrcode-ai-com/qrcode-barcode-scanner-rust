// SPDX-License-Identifier: MIT
// The packed order check of ../template/built-in-nodes/ read as a file: what n8n's template library
// asks of a submission, and the workflow's own code run on real reports, broken answers and hostile
// text. order-check-in-n8n.mjs runs the same file in a real n8n.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { after, test } from 'node:test';

const scanCore = createRequire(import.meta.url)('../dist/nodes/QrcodeBarcodeScanner/scanCore.js');
const folder = new URL('../template/built-in-nodes/', import.meta.url);
const source = readFileSync(new URL('packed-order-check.json', folder), 'utf8');
const listing = readFileSync(new URL('LISTING.md', folder), 'utf8');
const template = JSON.parse(source);
const node = (name) => template.nodes.find((candidate) => candidate.name === name);
const notes = template.nodes.filter(({ type }) => type.endsWith('.stickyNote'));
const steps = template.nodes.filter(({ type }) => !type.endsWith('.stickyNote'));
const label = (name) => readFileSync(new URL(`../../../fixtures/symbology/${name}`, import.meta.url));

after(() => scanCore.stopScanner());

/** Run the code of a Code node. `nodes` gives the items of the other nodes it reads. */
function run(name, input, nodes = {}, execution = {}) {
	const items = (list = []) => ({ all: () => list, first: () => list[0] });
	const wrap = (list) => list.map((item) => ('json' in item ? item : { json: item }));
	return new Function('$input', '$', '$execution', node(name).parameters.jsCode)(items(wrap(input)), (other) => items(wrap(nodes[other] ?? [])), execution);
}

test('the file is ready to share: built-in nodes, no credential, no private data, every link in place', () => {
	assert.ok(template.nodes.every(({ type }) => type.startsWith('n8n-nodes-base.')), 'built-in nodes only');
	assert.doesNotMatch(source, /"credentials"|"pinData"|"webhookId"|\/Users\/|\/home\//);
	assert.deepEqual([...new Set(source.match(/[\w.+-]+@[\w-]+\.[\w.]+/g))].sort(), ['label-check@example.com', 'team@example.com']);
	assert.equal(new Set(template.nodes.map(({ name }) => name)).size, template.nodes.length, 'node names are unique');
	const reached = new Set(steps.filter(({ type }) => /Trigger$/.test(type)).map(({ name }) => name));
	assert.equal(reached.size, 5, 'five ways to start');
	for (const [from, { main }] of Object.entries(template.connections)) {
		assert.ok(node(from), from);
		for (const link of main.flat()) { assert.ok(node(link.node), link.node); reached.add(link.node); }
	}
	assert.deepEqual(steps.map(({ name }) => name).filter((name) => !reached.has(name)), [], 'every node is connected');
	for (const text of [...steps.map(({ parameters }) => JSON.stringify(parameters))]) {
		for (const [, name] of text.matchAll(/\$\('([^']+)'\)/g)) assert.ok(node(name), `a node reads ${name}`);
	}
});

test('the notes follow the guidelines of the template library', () => {
	const words = (text) => text.split(/\s+/).filter(Boolean).length;
	const main = notes.filter(({ parameters }) => parameters.color === undefined);
	assert.equal(main.length, 1, 'one yellow note');
	const { content } = main[0].parameters;
	assert.ok(words(content) >= 100 && words(content) <= 300, `${words(content)} words in the yellow note`);
	for (const heading of ['How it works', 'Setup', 'Customization']) assert.ok(content.includes(`### ${heading}\n`), heading);
	assert.deepEqual(content.match(/^#+ .*/gm).slice(1), ['### How it works', '### Setup', '### Customization'], 'the three headings the library asks for, and no other');
	const part = (heading) => content.split(`### ${heading}\n`)[1].split('\n### ')[0].trim().split('\n');
	assert.ok(part('How it works').every((line, index) => line.startsWith(`${index + 1}. `)), 'numbered stages');
	assert.ok(part('Setup').every((line) => line.startsWith('- [ ] ')), 'one box to tick for each setup step');
	assert.equal(part('Setup').length, 7);
	assert.ok(part('Customization').every((line) => line.startsWith('- ')), 'one line for each change');
	assert.ok(main[0].parameters.width >= main[0].parameters.height, 'the library refuses a yellow note that is long and narrow');
	for (const [, name] of content.slice(content.indexOf('### Setup')).matchAll(/\*\*([A-Z][\w ]+)\*\*/g)) {
		if (!['Email', 'Ignore'].includes(name)) assert.ok(node(name), `the setup names a node: ${name}`);
	}
	assert.ok(notes.every((other) => other === main[0] || other.position[0] > main[0].position[0] || (other.position[0] === main[0].position[0] && other.position[1] > main[0].position[1])), 'the yellow note comes first');
	const pictures = notes.filter(({ name }) => name.startsWith('Picture: '));
	assert.equal(pictures.length, 3);
	for (const { parameters } of pictures) {
		const [, line, alt, address] = /^## [A-Z][^\n]{3,40}\n\n([^\n]+)\n\n!\[([^\]]{40,200})\]\((https:\/\/raw\.githubusercontent\.com\/qrcode-ai-com\/qrcode-barcode-scanner-rust\/[^)]+)#full-width\)$/.exec(parameters.content);
		assert.ok(words(line) <= 20 && words(alt) <= 40 && address.endsWith('.jpg') && parameters.color === 7, parameters.content);
	}
	const sections = notes.filter((other) => other.parameters.color === 7 && !pictures.includes(other));
	assert.equal(sections.length, 8);
	for (const { parameters } of sections) {
		// A short heading, then one or two short lines.
		assert.match(parameters.content, /^## (?:\d\. )?[A-Z][^\n]{3,40}\n\n[^\n]+$/);
		assert.ok(words(parameters.content) <= 24, parameters.content);
	}
	// The packer's way through the canvas is one row, numbered from left to right.
	const row = sections.filter(({ parameters }) => /^## \d/.test(parameters.content)).sort((a, b) => a.position[0] - b.position[0]);
	assert.deepEqual(row.map(({ parameters }) => parameters.content.slice(3, 5)), ['1.', '2.', '3.', '4.']);
	assert.equal(new Set(row.map(({ position }) => position[1])).size, 1, 'the four steps start at the same height');
	// No note covers another one: n8n returns a template whose notes overlap. Yellow and white, no other colour.
	const frame = ({ position: [x, y], parameters: { width, height } }) => [x, y, x + width, y + height];
	assert.equal(main.length + sections.length + pictures.length, notes.length);
	const edge = (side, pick) => pick(...notes.map((note) => frame(note)[side]));
	assert.equal(edge(2, Math.max) - edge(0, Math.min), 6176);
	assert.equal(edge(3, Math.max) - edge(1, Math.min), 1792);
	const large = notes;
	large.forEach((note, index) => large.slice(index + 1).forEach((other) => {
		const [a, b] = [frame(note), frame(other)];
		assert.ok(a[2] <= b[0] || b[2] <= a[0] || a[3] <= b[1] || b[3] <= a[1], `${note.name} covers ${other.name}`);
	}));
	// Every step sits in one section with its name, half a step wider on each side and written below it,
	// and under the two lines of the note. Nothing overlaps another step.
	const inside = ({ position: [x, y] }, note) => {
		const [left, top, right, bottom] = frame(note);
		return x - 48 >= left && y - 96 >= top && x + 96 + 48 <= right && y + 96 + 64 <= bottom;
	};
	for (const step of steps) assert.equal(sections.filter((section) => inside(step, section)).length, 1, `${step.name} is in one section`);
	// One grid for the whole canvas: the steps of a row share its height, whatever their section.
	const lanes = new Set(steps.map(({ position: [, y] }) => (y - 144) % 208));
	assert.deepEqual([...lanes], [0], 'every step stands on the grid');
	for (const step of steps) assert.equal((step.position[0] - sections.find((section) => inside(step, section)).position[0] - 80) % 224, 0, step.name);
	// A line goes to the right, except the one that comes back to the loop.
	for (const [from, { main: outs }] of Object.entries(template.connections)) for (const { node: to } of outs.flat()) {
		if (to !== 'Loop over the photos' || from !== 'Read the codes in the photo') assert.ok(node(to).position[0] > node(from).position[0], `${from} goes back to ${to}`);
	}
	for (const [index, step] of steps.entries()) for (const other of steps.slice(index + 1)) {
		assert.ok(Math.abs(step.position[0] - other.position[0]) >= 96 || Math.abs(step.position[1] - other.position[1]) >= 96, `${step.name} covers ${other.name}`);
	}
	// The notes and the page speak plain text: no long dash, no path of this repository.
	assert.doesNotMatch(source, /[\u2013\u2014]/);
	assert.doesNotMatch(listing, /[\u2013\u2014]/);
});

test('the listing names this exact file, one scanner image and the eleven pages', () => {
	assert.ok(listing.includes(createHash('sha256').update(source).digest('hex')), 'LISTING.md names this exact file');
	// The portal writes the title of the entry from the workflow: it opens with the same words.
	const title = listing.split('## Title\n\n')[1].split('\n')[0];
	assert.ok(title.startsWith(template.name.split(' ').slice(0, 3).join(' ')) && title.length <= 100, `the title opens with the name of the workflow: ${title}`);
	assert.equal(new Set(listing.match(/qrcode-barcode-scanner-http@sha256:[0-9a-f]{64}/g)).size, 1);
	const [, version] = /qrcode-barcode-scanner-http:(\d+\.\d+\.\d+)`/.exec(node('Overview').parameters.content);
	assert.ok(listing.includes(`This image is version ${version}.`));
	const pages = [...listing.matchAll(/\]\((https:\/\/qrcode-ai\.com\/[^)]+)\)/g)].map((match) => match[1]);
	assert.equal(new Set(pages).size, 11);
	assert.equal(pages.length, 11);
	assert.doesNotMatch(source, /qrcode-ai\.com\/en-US/, 'no such link on the canvas');
});

test('a decoded text is compared and shown, never opened or run', () => {
	const requests = steps.filter(({ type }) => type.endsWith('.httpRequest'));
	assert.equal(requests.length, 1);
	assert.match(requests[0].parameters.url, /^=\{\{ \$\('Set the scanner and emails'\)\.first\(\)\.json\.scannerUrl\.replace\([^)]*\) \}\}\/scan\?mode=full$/);
	assert.equal(requests[0].parameters.options.redirect.redirect.followRedirects, false);
	assert.ok(!steps.some(({ type }) => /executeCommand|ssh|executeWorkflow|\.html$/.test(type)));
	for (const { name, parameters } of steps.filter(({ type }) => type.endsWith('.code'))) {
		assert.doesNotMatch(parameters.jsCode, /\beval\b|\bFunction\b|require\(|import\(|fetch\(|\$helpers|this\.helpers/, name);
	}
});

const photo = (count) => Array.from({ length: count }, (_, index) => ({ json: { photo: index + 1, file: `${index + 1}.jpg` } }));
const judge = (...answers) => run('Check that every photo was read', answers, { 'Split into one item per photo': photo(answers.length), 'Shrink large photos': answers.map((answer) => (answer.shrink ? { error: answer.shrink } : {})) })[0].json;

test('a photo counts only when its scan is complete, whatever the version of the engine', async () => {
	const report = await scanCore.scanImage(label('mixed-code128-qr.png'), { profile: 'full', budgetMs: 0 });
	const codes = [{ code: 'https://qrc-ai.com/76xMa', photo: 1, copies: 1 }, { code: 'STOCK-4827', photo: 1, copies: 1 }];
	const change = (part) => ({ ...structuredClone(report), ...part });
	const trace = (part) => change({ trace: { ...report.trace, ...part } });
	const full = (part) => trace({ saturation: { ...report.trace.saturation, ...part } });
	assert.deepEqual(judge(report), { state: 'read', retake: [], stopped: [], countByHand: [], codes });
	assert.equal(judge(change({ versions: { ...report.versions, scanner: '0.16.0' } })).state, 'read', 'a later engine with the same report');
	const twins = await scanCore.scanImage(label('qr-twins-code128.png'), { profile: 'full', budgetMs: 0 });
	assert.deepEqual(judge(twins).codes.map(({ code, copies }) => [code, copies]), [['https://qrc-ai.com/occurrences', 2], ['STOCK-4827', 1]], 'two printed copies are two labels');
	const unsure = judge(full({ occurrences: true }));
	assert.deepEqual([unsure.state, unsure.countByHand, unsure.codes.length], ['read', [1], 2], 'the codes are known, their number is not');

	for (const [what, answer] of Object.entries({
		'cut by its budget': await scanCore.scanImage(label('mixed-code128-qr.png'), { profile: 'full', budgetMs: 1 }),
		'a reader that failed': trace({ engine_panics: 1 }),
		'a report that does not say it is complete': trace({ budget_exhausted: undefined }),
		'a report without its capacities': trace({ saturation: undefined }),
		'another shape of report': change({ detections: undefined }),
		'no version': change({ versions: undefined }),
		'a busy scanner': { error: { code: 'QRSHTTP_BUSY' } },
		'an engine failure': { error: { code: 'QRSHTTP_ENGINE' } },
		'a stopped scanner': { error: { message: 'connect ECONNREFUSED' } },
		'an empty answer': {},
	})) {
		const { state, codes: read, stopped } = judge(answer);
		assert.deepEqual([state, read, stopped.length], ['scanner problem', [], 1], what);
		if (what === 'cut by its budget') assert.deepEqual(stopped, ['The scan took too long and was stopped.']);
	}
	for (const [what, answer] of Object.entries({
		'no code': change({ detections: [] }),
		'more codes than a report holds': full({ detections: true }),
		'more reads than a scan holds': full({ reads: true }),
		'refused by the scanner': { error: { code: 'QRS-001' } },
		'too large for the scanner': { error: { code: 'QRSHTTP_INPUT_LIMIT' } },
		'refused by Edit Image': { shrink: 'unsupported image format', error: { message: 'no binary' } },
	})) {
		const { state, retake } = judge(answer);
		assert.deepEqual([state, retake.length], ['take again', 1], what);
		assert.match(retake[0], /^Photo 1 \(1\.jpg\): /);
	}
	// One bad photo stops the parcel, and a scanner problem says more than a blurred photo.
	assert.equal(judge(report, change({ detections: [] })).state, 'take again');
	assert.equal(judge(report, change({ detections: [] }), {}).state, 'scanner problem');
	// Text that is not text keeps its raw form, and control characters become a space.
	const [first] = report.detections;
	const spoken = (content) => judge(change({ detections: [{ ...first, content: { ...first.content, ...content } }] })).codes[0].code;
	assert.equal(spoken({ charset: 'unknown', raw: '//79', text: '\ufffd' }), 'base64://79');
	assert.equal(spoken({ text: ' 0109506000134352\u001d21SER42\r\n' }), '0109506000134352 21SER42');
});

test('the photos are numbered by file name, whatever order n8n gives them in', () => {
	const files = ['IMG_10.jpg', 'IMG_9.jpg', undefined, 'IMG_11.jpg'];
	const binary = Object.fromEntries(files.map((fileName, index) => [`photos_${index}`, { id: index, fileName }]));
	const items = run('Split into one item per photo', [], { 'Receive photos from the packer': [{ json: {}, binary }] });
	assert.deepEqual(items.map(({ json, binary: { photo: { id } } }) => [json.photo, json.file, id]), [[1, 'IMG_9.jpg', 1], [2, 'IMG_10.jpg', 0], [3, 'IMG_11.jpg', 3], [4, 'no name', 2]]);
	assert.deepEqual(run('Split into one item per photo', [], { 'Receive photos from the packer': [{ json: {} }] }), []);
});

test('the labels are counted with what the team taught, whatever their text', () => {
	const count = (codes, taught = []) => run('Count the labels per code', [], { 'Get the taught codes': taught, 'Check that every photo was read': [{ codes }] }).map(({ json }) => json);
	assert.deepEqual(count([{ code: 'A', photo: 1, copies: 2 }, { code: 'A', photo: 2, copies: 1 }, { code: 'B', photo: 2, copies: 1 }, { code: 'C', photo: 3, copies: 1 }],
		[{ code: 'B', action: 'ignore', counts_as: '' }, { code: 'C', action: 'count as', counts_as: 'A' }]), [{ code: 'A', quantity: 4, photos: [1, 2, 3] }]);
	assert.deepEqual(count([{ code: 'B', photo: 1, copies: 1 }], [{ code: 'B', action: 'ignore', counts_as: '' }]), [], 'nothing left to compare');
	for (const code of ['__proto__', 'constructor', 'toString']) assert.deepEqual(count([{ code, photo: 1, copies: 1 }], [{}]), [{ code, quantity: 1, photos: [1] }]);
	assert.equal({}.quantity, undefined);
	const lines = run('List the codes ordered', [], { 'Get the lines of the order': [{ code: ' A ', item: 'Mug', quantity: 1 }, { code: 'A', item: 'Mug, second box', quantity: 2 }, { code: 42, item: '', quantity: null }] });
	assert.deepEqual(lines.map(({ json }) => json), [{ code: 'A', item: 'Mug', quantity: 3 }, { code: '42', item: '42', quantity: 1 }]);
});

test('hostile text reaches the page and the message as text', () => {
	const write = (lines, { order = '1042', photos = 1 } = {}) => run('Write the page, email and log', lines, {
		'Receive photos from the packer': [{ order_number: order, user: { firstName: 'Ana', lastName: '<b>Packer' } }],
		'Check that every photo was read': [{ countByHand: [] }],
		'Split into one item per photo': Array.from({ length: photos }, (_, index) => ({ json: { photo: index + 1, file: `<${index + 1}>.jpg` } })),
		'Shrink large photos': Array.from({ length: photos }, (_, index) => ({ json: {}, binary: { photo: { id: index + 1 } } })),
	}, { resumeFormUrl: 'https://n8n.example.com/base/form-waiting/7?signature=x' })[0];
	const wrong = (code, more = {}) => ({ kind: 'wrong code', code, seen: 1, photos: '1', item: '', otherOrder: '', ...more });
	const { json } = write([wrong('<img src=x onerror=alert(1)>"\'&'), wrong('https://evil.example/a?b=1&c=<script>'), wrong('call evil.example now'), wrong('STOCK-1', { item: '<i>Mug', otherOrder: '<u>9' })]);
	assert.deepEqual([...new Set(json.message.match(/<\/?([a-z0-9]+)/g).map((tag) => tag.replace(/[</]/g, '')))].sort(), ['a', 'b', 'br', 'h2', 'img', 'li', 'p', 'ul']);
	assert.deepEqual(json.message.match(/<img [^>]*>/g), ['<img src="cid:photo_1" width="480">']);
	assert.doesNotMatch(json.details, /<(?!\/?b>|br>)/);
	assert.doesNotMatch(json.log, /</);
	assert.ok(json.details.includes('<b>https[:]//evil[.]example/a?b=1&#38;c=&#60;script&#62;</b>'));
	assert.ok(json.details.includes('<b>call evil[.]example now</b>'));
	assert.ok(json.details.includes('<b>STOCK-1</b> in photo 1 (&#60;1&#62;.jpg). It is &#60;i&#62;Mug, as on order &#60;u&#62;9.'));
	// Every link opens the form of this n8n, with the code as data.
	const links = [...json.message.matchAll(/href="([^"]*)"/g)].map((match) => new URL(match[1].replaceAll('&#39;', '\'')));
	assert.deepEqual(links.map(({ origin, pathname }) => origin + pathname), Array(4).fill('https://n8n.example.com/base/form/teach-a-code'));
	assert.equal(links[0].searchParams.get('code'), '<img src=x onerror=alert(1)>"\'&');
	assert.equal(write([wrong('A'.repeat(1501))]).json.message.includes('href='), false, 'no link longer than a browser takes');
	assert.ok(write([wrong('A'.repeat(4000))]).json.details.length < 300);
	// The title is plain text, and the subject of the message never holds a decoded text.
	assert.equal(write([wrong('X')], { order: ` ${'9'.repeat(80)} ` }).json.title, `Stop. Order ${'9'.repeat(60)} is not right yet.`);
	// Six photos at most, those of the wrong codes first.
	assert.deepEqual(Object.keys(write([wrong('X', { photos: '9, 11' })], { photos: 12 }).binary).sort(), ['photo_1', 'photo_11', 'photo_2', 'photo_3', 'photo_4', 'photo_9']);
	const good = write([{ code: 'STOCK-4827', quantity: 1 }]).json;
	assert.deepEqual([good.result, good.title, good.tellTeam, good.details], ['right', 'Order 1042 is right. Close the parcel.', false, '']);
});

test('a file of orders is loaded whole order by whole order, or not at all', () => {
	const check = (...lines) => run('Check every line of the file', lines)[0].json;
	const line = (order_number, item, code, quantity = '1') => ({ order_number, item, code, quantity });
	const good = check(line('7', 'Mug', 'A'), line('7', 'Mug again', 'A', '2'), line(' 8 ', '', 'B\r\nC', ''), line('', '', '', ''));
	assert.deepEqual(good, { orders: ['7', '8'], lines: [{ order_number: '7', item: 'Mug', code: 'A', quantity: 3 }, { order_number: '8', item: 'B C', code: 'B C', quantity: 1 }], title: '2 orders loaded, 2 codes to pack.', details: 'The packers can start.' });
	for (const quantity of ['0', '-1', '1.5', 'two', '1e999', 'NaN']) assert.deepEqual(check(line('7', 'Mug', 'A', quantity), line('8', 'Mug', 'A')).orders, ['8'], quantity);
	for (const code of ['5.90123E+12', '5,90123E+12', '4e12', '']) assert.deepEqual(check(line('7', 'Mug', 'B'), line('7', 'Mug', code), line('8', 'Mug', 'A')).orders, ['8'], code);
	assert.deepEqual(check(line('7', 'Mug', '1E5X')).orders, ['7'], 'a real code with an E is kept');
	const lost = check(line('7', 'Mug', 'A'), line('', '<img src=x>', 'B'));
	assert.deepEqual([lost.orders, lost.lines, lost.title, lost.details], [[], [], 'Nothing was loaded.', 'A line has no order number: &#34;&#60;img src=x&#62;&#34;.']);
	for (const input of [[], [{}], [{ error: 'Invalid Record Length' }], [{ name: 'x' }], [line('', '', '', '')]]) assert.deepEqual([check(...input).orders, check(...input).title], [[], 'Nothing was loaded.'], JSON.stringify(input));
	assert.match(check({ 'order_number;item;code': '7;Mug;A' }).details, /separated by semicolons/);
	const many = check(...Array.from({ length: 30 }, (_, index) => line(`<${index}>`, 'Mug', '')));
	assert.equal(many.details.split('<br>').length, 21);
	assert.ok(many.details.endsWith('<br>And 10 more.'));
	assert.doesNotMatch(many.details.replaceAll('<br>', ''), /</);
	for (const name of ['__proto__', 'constructor', 'toString']) assert.deepEqual(check(line(name, 'Mug', name)).lines, [{ order_number: name, item: 'Mug', code: name, quantity: 1 }]);
	// A thousand orders of ten lines stay quick.
	const start = performance.now();
	assert.equal(check(...Array.from({ length: 10000 }, (_, index) => line(`${index % 1000}`, 'Mug', `C${index}`))).lines.length, 10000);
	assert.ok(performance.now() - start < 1000);
});

test('a code of the order counts as itself, whatever was taught', () => {
	const count = (ordered) => run('Count the labels per code', [], { 'Get the taught codes': [{ code: 'B', action: 'ignore', counts_as: '' }], 'Check that every photo was read': [{ codes: [{ code: 'B', photo: 1, copies: 1 }] }], 'List the codes ordered': ordered }).map(({ json }) => json.code);
	assert.deepEqual([count([{ code: 'A' }]), count([{ code: 'A' }, { code: 'B' }])], [[], ['B']]);
});

test('the summary names the orders that nobody checked', () => {
	const write = (checks, orders) => run('Write the daily summary', orders, { 'Get the checks of today': checks })[0].json;
	const done = { order_number: '1', result: 'right', checked_by: 'Ana', detail: '' };
	assert.deepEqual(write([{}], [{}]), { subject: 'Label checks today: none', message: '<p>No order was checked today.</p>' });
	assert.equal(write([done], [{ order_number: '1' }, { order_number: '1' }]).subject, 'Label checks today: 1 orders, 0 still open');
	const two = write([done], [{ order_number: '1' }, { order_number: '<2>' }, { order_number: '<2>' }, { order_number: '3' }]);
	assert.equal(two.subject, 'Label checks today: 1 orders, 0 still open, 2 never checked');
	assert.ok(two.message.endsWith('<p>Loaded today and never checked: &#60;2&#62;, 3</p>'));
	assert.ok(write([{}], Array.from({ length: 130 }, (_, index) => ({ order_number: `${index}` }))).message.endsWith(', 99 and 30 more</p>'));
});
