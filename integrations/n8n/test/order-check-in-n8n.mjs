// SPDX-License-Identifier: MIT
// The packed order check of ../template/built-in-nodes/ used the way its setup note tells a person to
// use it: imported from its file in the editor of a real n8n, run once for its tables, connected to a
// mail server, published, then opened as a form in a browser the size of a phone. The scanner is the
// published image that LISTING.md names, on the same Docker network as n8n, with no public port.
//
//   node integrations/n8n/test/order-check-in-n8n.mjs --image IMAGE --work DIR [--screenshot PNG]
//
// Every check compares the page the packer reads, the message the team gets, the row of the log and
// the branches that ran with exact values: a wrong code, two codes in one photo, a blank image, a file
// that is not an image, a missing label, a wrong number of labels, an order nobody knows, a photo
// larger than the scanner accepts, a scan that takes too long, a stopped scanner and a stopped mail server. Codes
// are taught through the link of the message, unsafe lessons are refused, and the daily summary is
// read before the first check and after the last one. The canvas is measured first: no note, node or name covers
// another one. --screenshot saves it.
// Needs Docker, port 5678 and the playwright package in the current folder. It removes its containers
// and its network, and leaves its files in DIR.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createHash, randomBytes } from 'node:crypto';
import { chmodSync, copyFileSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { parseArgs } from 'node:util';
import { covered, crossed } from './canvas-room.mjs';

const { values: args } = parseArgs({ options: { image: { type: 'string' }, work: { type: 'string' }, screenshot: { type: 'string' } } });
for (const name of ['image', 'work']) if (!args[name]) throw new Error(`--${name} is required`);
const { chromium } = createRequire(join(process.cwd(), 'noop.js'))('playwright');

const here = new URL('.', import.meta.url);
const TEMPLATE = fileURLToPath(new URL('../template/built-in-nodes/packed-order-check.json', here));
const template = JSON.parse(readFileSync(TEMPLATE, 'utf8'));
const listing = readFileSync(new URL('../template/built-in-nodes/LISTING.md', here), 'utf8');
const SCANNER = /ghcr\.io\/qrcode-ai-com\/qrcode-barcode-scanner-http@sha256:[0-9a-f]{64}/.exec(listing)[0];
const label = (name) => fileURLToPath(new URL(`../../../fixtures/symbology/${name}`, here));

const work = resolve(args.work);
const mailbox = join(work, 'mail');
mkdirSync(mailbox, { recursive: true });
chmodSync(work, 0o777);
chmodSync(mailbox, 0o777); // the image runs as the user node, the runner's user is another one
copyFileSync(new URL('mail-sink.mjs', here), join(work, 'mail-sink.mjs'));
const PHOTOS = {
	mixed: label('mixed-code128-qr.png'), // a QR code with a link, and the Code 128 STOCK-4827
	parcel: fileURLToPath(new URL('../../../docs/assets/n8n/parcel.jpg', here)), // the photo of the setup note, with the same two codes
	blueMug: label('code128-stock-4827.png'),
	redMug: label('code128.png'), // QRCAI-0042
	pair: label('ean13-addon5-code128.png'), // the EAN 5901234123457 and STOCK-4827
	pdf417: label('pdf417.png'), // https://qrcode-ai.com/pdf417
	blank: join(work, 'blank.png'),
	notes: join(work, 'notes.png'),
	large: join(work, 'large.jpg'),
};
// The same 64 x 64 white PNG as the node's own tests: an image with no code.
writeFileSync(PHOTOS.blank, Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAEAAAABACAIAAAAlC+aJAAAAXklEQVR4nO3PMQ0AMAzAsPInvYLYYVWKESTzjhsd8KsBrQGtAa0BrQGtAa0BrQGtAa0BrQGtAa0BrQGtAa0BrQGtAa0BrQGtAa0BrQGtAa0BrQGtAa0BrQGtAa0BbQHKU9LC7/CP1AAAAABJRU5ErkJggg==', 'base64'));
writeFileSync(PHOTOS.notes, 'not an image');

const docker = (...parts) => execFileSync('docker', parts, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim();
const id = `order-check-${randomBytes(4).toString('hex')}`;
const names = { network: id, scanner: `${id}-scanner`, mail: `${id}-mail`, n8n: `${id}-n8n` };
const base = 'http://localhost:5678';
const wait = (ms) => new Promise((done) => setTimeout(done, ms));
async function until(what, ready, seconds = 60) {
	for (let attempt = 0; attempt < seconds * 4; attempt++) {
		const value = await ready();
		if (value) return value;
		await wait(250);
	}
	throw new Error(`${what}: not after ${seconds} s`);
}
/** n8n sends the data of an execution with every value once and a number wherever it is used. */
function unpack(text) {
	const values = JSON.parse(text);
	const done = new Map();
	const read = (index) => {
		if (done.has(index)) return done.get(index);
		const value = values[index];
		if (value === null || typeof value !== 'object') return value;
		const copy = Array.isArray(value) ? [] : {};
		done.set(index, copy);
		for (const key of Object.keys(value)) copy[key] = typeof value[key] === 'string' ? read(Number(value[key])) : value[key];
		return copy;
	};
	return read(0);
}

// The summary of the day counts what was checked since midnight in the zone of n8n, New York by
// default. A run that crossed that midnight lost its first orders, so n8n gets a zone where it is noon.
const offset = 12 - new Date().getUTCHours();
const zone = offset === 0 ? 'Etc/UTC' : `Etc/GMT${offset > 0 ? '-' : '+'}${Math.abs(offset)}`;

const version = docker('run', '--rm', '--entrypoint', 'n8n', args.image, '--version');
console.log(`n8n ${version}, image ${args.image}\nscanner ${SCANNER}`);
docker('network', 'create', names.network);
let browser;
try {
	docker('run', '-d', '--name', names.scanner, '--network', names.network, '--network-alias', 'label-scanner',
		'--read-only', '--cap-drop', 'ALL', '--security-opt', 'no-new-privileges', SCANNER);
	docker('run', '-d', '--name', names.mail, '--network', names.network, '--network-alias', 'mail', '-v', `${work}:/work`,
		'--entrypoint', 'node', args.image, '/work/mail-sink.mjs', '/work/mail');
	docker('run', '-d', '--name', names.n8n, '--network', names.network, '-p', '127.0.0.1:5678:5678', '-e', 'N8N_DIAGNOSTICS_ENABLED=false',
		'-e', 'N8N_VERSION_NOTIFICATIONS_ENABLED=false', '-e', 'N8N_PERSONALIZATION_ENABLED=false', '-e', `GENERIC_TIMEZONE=${zone}`, args.image);
	await until('n8n ready', () => fetch(`${base}/healthz/readiness`).then((answer) => answer.ok, () => false), 120);

	// 1. A throwaway owner, signed in in the browser that does everything below.
	browser = await chromium.launch();
	const context = await browser.newContext({ viewport: { width: 5200, height: 1900 }, colorScheme: 'light' });
	const page = await context.newPage();
	page.setDefaultTimeout(60000);
	await page.goto(`${base}/setup`);
	/** The editor's own REST API, called from its page as the signed-in owner. */
	async function rest(method, path, body) {
		const answer = await page.evaluate(async ([verb, url, json]) => {
			const headers = { 'content-type': 'application/json', 'browser-id': localStorage.getItem('n8n-browserId') ?? '' };
			const response = await fetch(url, { method: verb, headers, body: json });
			return { ok: response.ok, status: response.status, text: await response.text() };
		}, [method, `/rest${path}`, body && JSON.stringify(body)]);
		assert.ok(answer.ok, `${method} ${path}: HTTP ${answer.status} ${answer.text.slice(0, 300)}`);
		return answer.text ? JSON.parse(answer.text).data : undefined;
	}
	await rest('POST', '/owner/setup', { email: 'owner@example.com', firstName: 'Ana', lastName: 'Packer', password: `Check-${randomBytes(9).toString('base64url')}1` });

	// 2. The file, imported in the editor and unchanged by it.
	await page.goto(`${base}/workflow/new`);
	await page.locator('[data-test-id="canvas"]').waitFor();
	await page.setInputFiles('[data-test-id="workflow-import-input"]', TEMPLATE);
	const skip = page.getByRole('button', { name: 'Skip' }); // n8n 3 offers its MCP connector first
	const drawn = page.locator('[data-test-id="canvas-node"]').first();
	await skip.or(drawn).first().waitFor();
	if (await skip.count()) await skip.click();
	await drawn.waitFor();
	const [flow] = await until('the workflow saved', async () => {
		const list = await rest('GET', '/workflows');
		return list.length ? list : undefined;
	});
	let saved = await rest('GET', `/workflows/${flow.id}`);
	const shape = (nodes) => Object.fromEntries(nodes.map((node) => [node.name, [node.type, node.typeVersion, node.parameters]]));
	assert.equal(saved.name, template.name);
	assert.deepEqual(shape(saved.nodes), shape(template.nodes), 'the import keeps every node');
	assert.deepEqual(saved.connections, template.connections);

	// 3. The setup of the yellow note: the tables, the mail credential on both Send nodes, publish.
	const press = async (trigger) => {
		const before = (await rest('GET', '/executions?limit=1')).results[0]?.id;
		await page.goto(`${base}/workflow/${flow.id}`);
		await page.locator(`[data-test-id="execute-workflow-button-${trigger}"]`).click({ force: true });
		return await finished(before);
	};
	/** The execution that came after `before`, once it is over: its nodes and what they wrote. */
	const finished = async (before) => {
		const last = await until('the execution finished', async () => {
			const [execution] = (await rest('GET', '/executions?limit=1')).results;
			return execution && execution.id !== before && !['new', 'running', 'waiting'].includes(execution.status) ? execution : undefined;
		});
		assert.equal(last.status, 'success', `execution ${last.id}`);
		return { id: last.id, ran: unpack((await rest('GET', `/executions/${last.id}`)).data).resultData.runData };
	};
	const project = await rest('GET', '/projects/personal');
	const table = async (name) => (await rest('GET', `/projects/${project.id}/data-tables`)).data.find((row) => row.name === name);
	const rows = async (name) => (await rest('GET', `/projects/${project.id}/data-tables/${(await table(name)).id}/rows?take=100`)).data
		.sort((a, b) => a.id - b.id).map(({ id: row, createdAt, updatedAt, ...columns }) => columns);
	const example = { order_number: '1042', item: 'Winter lemons', code: 'STOCK-4827', quantity: 1 };
	for (let time = 0; time < 2; time++) {
		await press('Start the setup');
		assert.deepEqual(await rows('label_check_orders'), [example], 'run once or twice, the example is there once');
	}
	const credential = await rest('POST', '/credentials', { name: 'Test mail', type: 'smtp', data: { user: '', password: '', host: 'mail', port: 2525, secure: false, disableStartTls: true, hostName: '' } });
	const senders = saved.nodes.filter((node) => node.type.endsWith('.emailSend'));
	assert.deepEqual(senders.map((node) => node.name).sort(), ['Email the daily summary', 'Email the problem to the team']);
	for (const node of senders) node.credentials = { smtp: { id: credential.id, name: credential.name } };
	saved = await rest('GET', `/workflows/${flow.id}`).then(({ versionId }) => rest('PATCH', `/workflows/${flow.id}`, { nodes: saved.nodes, connections: saved.connections, versionId }));
	await rest('POST', `/workflows/${flow.id}/activate`, { versionId: saved.versionId });

	// The canvas as this n8n draws it: every note, node and name has its own room.
	await page.goto(`${base}/workflow/${flow.id}`);
	await drawn.waitFor();
	await page.locator('[data-test-id="zoom-to-fit"]').click();
	await wait(1500);
	const crowded = [...await covered(page), ...await crossed(page)];
	console.log(`canvas: ${crowded.length ? crowded.join('; ') : 'nothing covers anything else, no line crosses another'}`);
	if (args.screenshot) {
		// The part of the canvas that holds the workflow, without the buttons of the editor.
		const boxes = await page.locator('.vue-flow__node').evaluateAll((nodes) => nodes.map((node) => node.getBoundingClientRect().toJSON()));
		const [left, top] = [Math.min(...boxes.map((box) => box.left)) - 24, Math.min(...boxes.map((box) => box.top)) - 24];
		await page.screenshot({ path: args.screenshot, clip: { x: left, y: top,
			width: Math.max(...boxes.map((box) => box.right)) + 24 - left, height: Math.max(...boxes.map((box) => box.bottom)) + 24 - top } });
		console.log(`canvas ${args.screenshot} sha256 ${createHash('sha256').update(readFileSync(args.screenshot)).digest('hex')}`);
	}
	assert.deepEqual(crowded, []);
	await page.setViewportSize({ width: 1280, height: 800 });

	// 4. The mailbox: every message as it was sent.
	let read = 0;
	const messages = () => readdirSync(mailbox).filter((name) => name.endsWith('.eml')).length;
	/** The next message, decoded: its subject, its text without tags, its links and its pictures. */
	const nextMessage = async () => {
		await until('a message', () => messages() > read, 20);
		const source = readFileSync(join(mailbox, `${++read}.eml`), 'latin1').replace(/\r\n/g, '\n');
		const unfold = source.slice(0, source.indexOf('\n\n')).replace(/\n[ \t]+/g, ' ');
		const parts = source.split(/\n--[^\n]+\n/).filter((part) => /^content-type: (text|image)\//im.test(part.slice(0, part.indexOf('\n\n'))));
		const body = (part) => {
			const head = part.slice(0, part.indexOf('\n\n')).toLowerCase();
			const content = part.slice(part.indexOf('\n\n') + 2);
			if (head.includes('base64')) return Buffer.from(content, 'base64');
			if (!head.includes('quoted-printable')) return Buffer.from(content, 'latin1');
			return Buffer.from(content.replace(/=\n/g, '').replace(/=([0-9A-F]{2})/g, (_, hex) => String.fromCharCode(Number.parseInt(hex, 16))), 'latin1');
		};
		const html = body(parts.find((part) => /^content-type: text\/html/im.test(part)) ?? source).toString('utf8');
		return {
			subject: /^subject: (.*)$/im.exec(unfold)[1], from: /^from: (.*)$/im.exec(unfold)[1], to: /^to: (.*)$/im.exec(unfold)[1],
			lines: [...html.matchAll(/<li>(.*?)<\/li>/g)].map((match) => match[1].replace(/<[^>]*>/g, '')),
			numbers: Object.fromEntries([...html.matchAll(/<tr><td>(.*?)<\/td><td><b>(.*?)<\/b>/g)].map((match) => [match[1], Number(match[2])])),
			links: [...html.matchAll(/href="([^"]*)"/g)].map((match) => match[1]),
			pictures: parts.filter((part) => /^content-type: image\//im.test(part)).map((part) => pixels(body(part))),
			html,
		};
	};
	/** The width and the height of a PNG. */
	const pixels = (png) => [png.readUInt32BE(16), png.readUInt32BE(20)];
	const sha = (file) => createHash('sha256').update(readFileSync(file)).digest('hex');

	// 5. Before the first check, the summary says that nothing was checked.
	await press('Every day at 17:00');
	{
		const { subject, html, from, to } = await nextMessage();
		assert.deepEqual([subject, from, to], ['Label checks today: none, 1 never checked', 'label-check@example.com', 'team@example.com']);
		assert.match(html, /No order was checked today\.<\/p><p>Loaded today and never checked: 1042<\/p>/);
	}

	// A photo of 24 megapixels, as phones take them. The scanner refuses more than 16.
	await page.goto(`${base}/home/workflows`);
	const large = await page.evaluate(async (source) => {
		const picture = await createImageBitmap(await (await fetch(source)).blob());
		const canvas = new OffscreenCanvas(6000, 4000);
		const paint = canvas.getContext('2d');
		paint.fillStyle = 'white';
		paint.fillRect(0, 0, 6000, 4000);
		paint.drawImage(picture, 0, 0, 5950, 4000);
		const bytes = new Uint8Array(await (await canvas.convertToBlob({ type: 'image/jpeg', quality: 0.9 })).arrayBuffer());
		return Array.from(bytes, (byte) => byte.toString(16).padStart(2, '0')).join('');
	}, `data:image/png;base64,${readFileSync(PHOTOS.mixed, 'base64')}`);
	writeFileSync(PHOTOS.large, Buffer.from(large, 'hex'));

	// 6. The packer, on a phone.
	const phone = await context.newPage();
	await phone.setViewportSize({ width: 412, height: 860 });
	phone.setDefaultTimeout(60000);
	let consents = 0;
	/** Open a form of the workflow. The first time, n8n asks to run it with the owner's account. */
	const openForm = async (url, button) => {
		await phone.goto(url);
		const allow = phone.getByRole('button', { name: 'Allow access' });
		const send = phone.getByRole('button', { name: button, exact: true });
		await allow.or(send).first().waitFor();
		if (await allow.count()) { consents++; await allow.click(); await send.waitFor(); }
		return send;
	};
	let card;
	/** Press the button and read the page that ends the form: its title, then its lines. */
	const answer = async (send) => {
		await send.click();
		await phone.waitForURL(/\/form-waiting\//);
		const text = await until('the last page', async () => (await phone.locator('body').innerText()).trim());
		card = await phone.locator('.card').evaluate((box) => {
			const { left, right } = box.getBoundingClientRect();
			return { fits: left >= 0 && right <= document.documentElement.clientWidth && document.documentElement.scrollWidth <= document.documentElement.clientWidth, back: getComputedStyle(box).backgroundColor, ink: getComputedStyle(box.querySelector('h1')).color };
		});
		assert.ok(card.fits, `wider than the phone: ${text}`);
		return text.split('\n').map((line) => line.trim()).filter(Boolean);
	};
	const RESULTS = ['Report a missing label', 'Report a wrong number', 'Report a wrong code', 'Explain what failed', 'Show that the order is unknown'];
	const receipt = [];
	/** One parcel: the page, the branches that ran, the messages sent and the row of the log. */
	const check = async (what, order, photos, expected) => {
		const [{ id: before }] = (await rest('GET', '/executions?limit=1')).results;
		const logged = (await rows('label_check_log')).length;
		const send = await openForm(`${base}/form/check-a-parcel`, 'Check the parcel');
		await phone.locator('input[type=text]').fill(order);
		await phone.locator('input[type=file]').setInputFiles(photos.map((name) => PHOTOS[name]));
		const shown = await answer(send);
		const { ran } = await finished(before);
		const log = (await rows('label_check_log')).slice(logged).map((row) => [row.order_number, row.checked_by, row.result, row.missing, row.wrong_number, row.wrong_code, row.photos]);
		const got = { page: shown, branches: RESULTS.filter((name) => ran[name]), messages: messages() - read, log };
		if (typeof expected.page === 'function') { assert.ok(expected.page(shown), `${what}: ${shown.join(' / ')}`); got.page = expected.page = shown; }
		if (expected.log) {
			const back = { right: 'rgb(11, 122, 62)', difference: 'rgb(194, 50, 28)' }[expected.log[0]] ?? 'rgb(138, 90, 0)';
			assert.deepEqual([card.back, card.ink], [back, 'rgb(255, 255, 255)'], `the color of the answer: ${what}`);
		}
		assert.deepEqual(got, { ...expected, log: expected.log ? [[order, 'Ana Packer', ...expected.log]] : [] }, what);
		receipt.push({ what, order, photos, ...got });
		console.log(`${what}: ${shown[0]}`);
		return ran;
	};
	// The orders of the day, from files. The table is read after each one.
	const load = async (name, content) => {
		const file = join(work, name);
		writeFileSync(file, content);
		const [{ id: before }] = (await rest('GET', '/executions?limit=1')).results;
		const send = await openForm(`${base}/form/load-orders`, 'Load the orders');
		await phone.locator('input[type=file]').setInputFiles(file);
		const shown = await answer(send);
		await finished(before);
		console.log(`${name}: ${shown.join(' / ')}`);
		return shown;
	};
	const list = () => rows('label_check_orders').then((all) => all.map((row) => [row.order_number, row.item, row.code, row.quantity]));
	const first = [['1042', 'Winter lemons', 'STOCK-4827', 1]];
	assert.deepEqual(await load('semicolons.csv', 'order_number;item;code;quantity\n1043;Red mug;QRCAI-0042;1\n'),
		['Nothing was loaded.', 'The columns of this file are separated by semicolons. Set the option Delimiter of the step "Read the CSV file" to ; and load the file again.']);
	assert.deepEqual(await load('columns.csv', 'order,item\n1043,Red mug\n'), ['Nothing was loaded.', 'The first row must name the columns: order_number, item, code, quantity.']);
	assert.deepEqual(await load('empty.csv', 'order_number,item,code,quantity\n'), ['Nothing was loaded.', 'The first row must name the columns: order_number, item, code, quantity.']);
	assert.deepEqual(await load('torn.csv', 'order_number,item,code,quantity\n1043,Red mug\n'), ['Nothing was loaded.', 'This file cannot be read as CSV. Check that every row has the same number of columns.']);
	assert.deepEqual(await load('no-order.csv', 'order_number,item,code,quantity\n1043,Red mug,QRCAI-0042,1\n,Gift box,5901234123457,1\n'), ['Nothing was loaded.', 'A line has no order number: "Gift box".']);
	assert.deepEqual(await list(), first, 'a refused file changes nothing');
	assert.deepEqual(await load('mixed.csv', 'order_number,item,code,quantity\n1043,Old mug,OLD-1,3\n1046,Gift box,5.90123E+12,1\n1047,<b>Lamp,LAMP-1,0\n1047,Bulb,,1\n'), ['1 order loaded, 1 code to pack.',
		'Order 1046 is left out: a spreadsheet shortened the code "5.90123E+12". Format that column as text and export the file again.',
		'Order 1047 is left out: the quantity "0" is not a whole number above 0; no code for "Bulb".']);
	assert.deepEqual(await list(), [...first, ['1043', 'Old mug', 'OLD-1', 3]], 'an order with one doubtful line is not half loaded');
	// A file as Excel writes it: a byte order mark, Windows line ends, quoted commas, an empty row, a code printed on two lines of one order.
	assert.deepEqual(await load('orders.csv', '\ufeffOrder_Number,Item,Code,Quantity\r\n1043,Red mug,QRCAI-0042,1\r\n1044,"Winter lemons",STOCK-4827,1\r\n1044,"Gift box, large",5901234123457,\r\n,,,\r\n1045,Winter lemons, STOCK-4827 ,1\r\n1045,"Winter lemons, second box",STOCK-4827,1\r\n'),
		['3 orders loaded, 4 codes to pack.', 'The packers can start.']);
	assert.deepEqual(await list(), [...first, ['1043', 'Red mug', 'QRCAI-0042', 1], ['1044', 'Winter lemons', 'STOCK-4827', 1], ['1044', 'Gift box, large', '5901234123457', 1], ['1045', 'Winter lemons', 'STOCK-4827', 2]], 'a loaded order replaces the old one');

	const right = (order) => ({ page: [`Order ${order} is right. Close the parcel.`], branches: [], messages: 0, log: ['right', 0, 0, 0, 1] });
	const stop = (order) => `Stop. Order ${order} is not right yet.`;
	const again = (...lines) => ({ page: ['Take the photo again.', ...lines], branches: ['Explain what failed'], messages: 0 });
	const NO_CODE = 'no code found. Move closer, avoid glare and keep the whole label in the picture.';
	const NOT_A_PHOTO = 'this file is not a photo the scanner can read.';

	await check('one photo with the right code and a link', '1042', ['mixed'], {
		page: [stop('1042'), 'Wrong code: https[:]//qrc-ai[.]com/76xMa in photo 1 (mixed-code128-qr.png). No order has it.'],
		branches: ['Report a wrong code'], messages: 1, log: ['difference', 0, 0, 1, 1] });
	const difference = await nextMessage();
	assert.equal(difference.subject, stop('1042'));
	assert.deepEqual(difference.lines, ['Wrong code: https[:]//qrc-ai[.]com/76xMa in photo 1 (mixed-code128-qr.png). No order has it.', 'https[:]//qrc-ai[.]com/76xMa: ignore it or count it as an item']);
	assert.deepEqual(difference.links, [`${base}/form/teach-a-code?code=https%3A%2F%2Fqrc-ai.com%2F76xMa`], 'the only link opens this n8n');
	assert.deepEqual(difference.pictures, [pixels(readFileSync(PHOTOS.mixed))], 'the photo, which n8n encoded again at its own size');

	await check('the label of another item', '1042', ['redMug'], {
		page: [stop('1042'), 'Missing: Winter lemons, code STOCK-4827. 1 to pack.', 'Wrong code: QRCAI-0042 in photo 1 (code128.png). It is Red mug, as on order 1043.'],
		branches: ['Report a missing label', 'Report a wrong code'], messages: 1, log: ['difference', 1, 0, 1, 1] });
	assert.equal((await nextMessage()).lines[1], 'Wrong code: QRCAI-0042 in photo 1 (code128.png). It is Red mug, as on order 1043.');
	await check('the right label', '1042', ['blueMug'], right('1042'));
	await check('two codes in one photo', '1044', ['pair'], right('1044'));
	await check('a blank image', '1042', ['blank'], { ...again(`Photo 1 (blank.png): ${NO_CODE}`), log: ['photo again', 0, 0, 0, 1] });
	await check('a file that is not an image', '1042', ['notes'], { ...again(`Photo 1 (notes.png): ${NOT_A_PHOTO}`), log: ['photo again', 0, 0, 0, 1] });
	await check('good photos and bad ones', '1042', ['blueMug', 'notes', 'blank'], { ...again(`Photo 1 (blank.png): ${NO_CODE}`, `Photo 3 (notes.png): ${NOT_A_PHOTO}`), log: ['photo again', 0, 0, 0, 3] });
	await check('one label of two', '1045', ['blueMug'], {
		page: [stop('1045'), 'Wrong number: Winter lemons, code STOCK-4827. 1 seen, 2 ordered.'],
		branches: ['Report a wrong number'], messages: 1, log: ['difference', 0, 1, 0, 1] });
	await nextMessage();
	await check('the same label in two photos', '1045', ['blueMug', 'blueMug'], { ...right('1045'), log: ['right', 0, 0, 0, 2] });
	await check('an order nobody knows', '9999', ['blueMug'], {
		page: ['This order is not in the list.', 'Check the number on the packing slip and send the photos again.'],
		branches: ['Show that the order is unknown'], messages: 0 });

	// 7. A person teaches a code through the link of the message. The next check knows it.
	const teach = async (url, action, countsAs = '') => {
		const send = await openForm(url, 'Save');
		await phone.locator('select').selectOption({ label: action });
		await phone.locator('input[type=text]').nth(1).fill(countsAs);
		return (await answer(send))[0];
	};
	const lesson = (code) => `${base}/form/teach-a-code?code=${encodeURIComponent(code)}`;
	const IGNORE = 'Ignore it on every parcel';
	const COUNT = 'Count it as another code';
	assert.equal(await teach(lesson('STOCK-4827'), IGNORE), 'Nothing was saved.', 'a code of the order list cannot be ignored');
	assert.equal(await teach(lesson('SUPPLIER-1'), COUNT, 'NOT-IN-THE-LIST'), 'Nothing was saved.', 'the other code must be in the order list');
	assert.equal(await teach(lesson('SUPPLIER-1'), COUNT), 'Nothing was saved.');
	assert.equal(await teach(difference.links[0], IGNORE), 'Saved.');
	assert.equal(await teach(lesson('https://qrcode-ai.com/pdf417'), COUNT, 'STOCK-4827'), 'Saved.');
	assert.equal(await teach(lesson('https://qrcode-ai.com'), IGNORE), 'Saved.');
	assert.deepEqual(await rows('label_check_codes'), [
		{ code: 'https://qrc-ai.com/76xMa', action: 'ignore', counts_as: '', taught_by: 'owner@example.com' },
		{ code: 'https://qrcode-ai.com/pdf417', action: 'count as', counts_as: 'STOCK-4827', taught_by: 'owner@example.com' },
		{ code: 'https://qrcode-ai.com', action: 'ignore', counts_as: '', taught_by: 'owner@example.com' },
	]);
	await check('the first photo again, its link taught', '1042', ['mixed'], right('1042'));
	await check('the photo of a parcel of the setup note', '1042', ['parcel'], right('1042'));
	await check('a code that stands for another', '1042', ['pdf417'], right('1042'));
	assert.equal(consents, 3, 'n8n asked once for each form');
	// The ignored link is now an item of an order: it counts as itself again.
	assert.deepEqual(await load('taught.csv', 'order_number,item,code,quantity\n1048,Winter lemons,STOCK-4827,1\n1048,Sticker,https://qrc-ai.com/76xMa,1\n'), ['1 order loaded, 2 codes to pack.', 'The packers can start.']);
	await check('an ignored code that an order asks for', '1048', ['mixed'], right('1048'));
	await check('the same photo for another order', '1042', ['mixed'], right('1042'));

	// The copies of a code can be unsure in a large picture. The page then says so, and never less.
	const ran = await check('a photo of 24 megapixels', '1042', ['large'], { ...right('1042'), page: ([title, line]) =>
		title === 'Order 1042 is right. Close the parcel.' ? line === undefined
			: title === 'The codes of order 1042 are right. Count the labels by hand.' && line === 'In photo 1 (large.jpg), the scanner read every code, but is not sure how many labels carry it.' });
	assert.equal(ran['Read the codes in the photo'].length, 1);

	// 8. A scan cut by its time budget, then the scanner stopped, then the mail server. None may pass
	// for a good parcel. The scan of this photo takes about 0.4 s of processor time and its budget is
	// 4 s: a 25th of a processor makes it last about 10 s, past the budget and before n8n's 30 s.
	docker('update', '--cpus', '0.04', names.scanner);
	await check('a scan that takes too long', '1042', ['mixed'], {
		page: ['Order 1042 is not checked. Check it by hand.', 'The scan took too long and was stopped.'], branches: ['Explain what failed'], messages: 1, log: ['not checked', 0, 0, 0, 1] });
	assert.deepEqual((await nextMessage()).lines, ['The scan took too long and was stopped.']);
	docker('update', '--cpus', '2', names.scanner);
	docker('stop', '-t', '2', names.scanner);
	await check('the scanner stopped', '1042', ['blueMug'], {
		page: ['Order 1042 is not checked. Check it by hand.', 'The scanner did not answer.'], branches: ['Explain what failed'], messages: 1, log: ['not checked', 0, 0, 0, 1] });
	assert.equal((await nextMessage()).subject, 'Order 1042 is not checked. Check it by hand.');
	docker('start', names.scanner);
	await until('the scanner ready', () => docker('inspect', '-f', '{{.State.Health.Status}}', names.scanner) === 'healthy');
	docker('stop', '-t', '2', names.mail);
	await check('the mail server stopped', '1042', ['redMug'], {
		page: [stop('1042'), 'Missing: Winter lemons, code STOCK-4827. 1 to pack.', 'Wrong code: QRCAI-0042 in photo 1 (code128.png). It is Red mug, as on order 1043.', 'The message to the team could not be sent. Tell them yourself.'],
		branches: ['Report a missing label', 'Report a wrong code'], messages: 0, log: ['difference', 1, 0, 1, 1] });
	docker('start', names.mail);

	// 9. The summary of the day. Order 1042 was right before its last check, which was not.
	await press('Every day at 17:00');
	const summary = await nextMessage();
	assert.equal(summary.subject, 'Label checks today: 4 orders, 1 still open, 1 never checked');
	assert.deepEqual(summary.numbers, { 'Orders checked': 4, 'Orders right': 3, 'Orders still open': 1, 'Orders never checked': 1, 'Missing labels': 2, 'Wrong numbers of labels': 1, 'Wrong codes': 3, 'Photos taken again': 3, 'Checks stopped by the scanner': 2 });
	assert.deepEqual(summary.lines, ['1042 (Ana Packer): Missing: Winter lemons, code STOCK-4827. 1 to pack. | Wrong code: QRCAI-0042 in photo 1 (code128.png). It is Red mug, as on order 1043.']);
	assert.match(summary.html, /<p>Loaded today and never checked: 1043<\/p>/);
	assert.equal(messages(), read, 'no message was left unread');
	writeFileSync(join(work, 'order-check.json'), JSON.stringify({ n8n: version, scanner: SCANNER, template: sha(TEMPLATE), checks: receipt, summary: summary.numbers }, null, 2));

	// 10. Deleted, with nothing left behind in n8n.
	await rest('POST', `/workflows/${flow.id}/archive`);
	// n8n unpublishes in the background, and answers 409 until that is over.
	await until('the workflow deleted', () => rest('DELETE', `/workflows/${flow.id}`).then(() => true, (error) => {
		if (!error.message.includes('HTTP 409')) throw error;
	}));
	assert.deepEqual(await rest('GET', '/workflows'), []);
	console.log(`n8n ${version}: template imported, set up, ${receipt.length} parcels checked, 6 lessons, 2 summaries, deleted`);
} catch (error) {
	execFileSync('docker', ['logs', '--tail', '40', names.n8n], { stdio: 'inherit' });
	throw error;
} finally {
	await browser?.close();
	for (const name of [names.n8n, names.mail, names.scanner]) execFileSync('docker', ['rm', '-f', name], { stdio: 'ignore' });
	execFileSync('docker', ['network', 'rm', names.network], { stdio: 'ignore' });
}
