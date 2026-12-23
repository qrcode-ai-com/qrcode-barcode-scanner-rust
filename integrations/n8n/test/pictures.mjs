// SPDX-License-Identifier: MIT
// The picture of the README: the published node in a running n8n, on the photo of a menu card.
//
//   npm install --prefix APP n8n playwright-core
//   npm install --prefix HOME/.n8n/nodes @qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner
//   node test/pictures.mjs --app APP --home HOME [--chrome BINARY] [--out DIR]
//
// HOME is a new folder: n8n keeps its database there, and the script makes a throwaway owner with a
// random password. n8n listens on 127.0.0.1 with telemetry and version notices off. The workflow
// reads cafe.jpg, a photo of docs/assets/scenes, scans it and checks its link. The script runs it in
// the editor, opens the photo and the result of the node in the log panel, and stops unless the
// result holds the link of the photo. It writes workflow-light.png and workflow-dark.png; the two
// files in docs/assets/n8n are these, reduced to 256 colours with pngquant. They stay out of this
// folder because the build copies every PNG of it into the npm package.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { randomBytes, randomUUID } from 'node:crypto';
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, rmSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { parseArgs } from 'node:util';

const { values: args } = parseArgs({
	options: { app: { type: 'string' }, home: { type: 'string' }, chrome: { type: 'string' }, out: { type: 'string', default: 'out/pictures' } },
});
assert.ok(args.app && args.home, '--app and --home are required');
const app = resolve(args.app);
const home = resolve(args.home);
const out = resolve(args.out);
assert.ok(!existsSync(join(home, '.n8n/database.sqlite')), `${home} already holds an n8n database: name a new folder`);
const { chromium } = createRequire(join(app, 'package.json'))('playwright-core');
const LINK = 'https://qrcode-ai.com/qr-code-generator';
const SCAN = 'Read the codes';
const PORT = '15678';
const BASE = `http://127.0.0.1:${PORT}`;

const photos = mkdtempSync(join(tmpdir(), 'menu-cards-'));
copyFileSync(fileURLToPath(new URL('../../../docs/assets/scenes/cafe.jpg', import.meta.url)), join(photos, 'menu-card.jpg'));
const node = (name, type, typeVersion, position, parameters = {}) => ({ id: randomUUID(), name, type, typeVersion, position, parameters });
const to = (...names) => ({ main: names.map((name) => [{ node: name, type: 'main', index: 0 }]) });
const workflow = {
	name: 'Check the menu cards before printing',
	settings: { executionOrder: 'v1' },
	nodes: [
		node('Start', 'n8n-nodes-base.manualTrigger', 1, [0, 0]),
		node('Get the photo', 'n8n-nodes-base.readWriteFile', 1.1, [200, 0], { operation: 'read', fileSelector: join(photos, 'menu-card.jpg'), options: {} }),
		node(SCAN, '@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner.qrcodeBarcodeScanner', 1, [400, 0], { profile: 'full', options: { includeReport: false } }),
		node('Right link?', 'n8n-nodes-base.if', 2.2, [600, 0], {
			conditions: {
				options: { caseSensitive: true, leftValue: '', typeValidation: 'strict', version: 2 },
				combinator: 'and',
				conditions: [{ id: randomUUID(), leftValue: '={{ $json.texts }}', rightValue: LINK, operator: { type: 'array', operation: 'contains', rightType: 'any' } }],
			},
			options: {},
		}),
		node('Send to print', 'n8n-nodes-base.noOp', 1, [810, -90]),
		node('Fix the card', 'n8n-nodes-base.noOp', 1, [810, 90]),
	],
	connections: { Start: to('Get the photo'), 'Get the photo': to(SCAN), [SCAN]: to('Right link?'), 'Right link?': to('Send to print', 'Fix the card') },
};

const server = spawn(join(app, 'node_modules/.bin/n8n'), ['start'], {
	stdio: 'ignore',
	env: {
		...process.env, N8N_USER_FOLDER: home, N8N_PORT: PORT, N8N_LISTEN_ADDRESS: '127.0.0.1', N8N_SECURE_COOKIE: 'false', N8N_RESTRICT_FILE_ACCESS_TO: photos,
		N8N_DIAGNOSTICS_ENABLED: 'false', N8N_VERSION_NOTIFICATIONS_ENABLED: 'false', N8N_PERSONALIZATION_ENABLED: 'false', N8N_DYNAMIC_BANNERS_ENABLED: 'false',
	},
});
const browserId = randomBytes(16).toString('hex');
let cookie = '';
async function rest(path, body) {
	const answer = await fetch(BASE + path, { method: 'POST', headers: { 'content-type': 'application/json', 'browser-id': browserId, cookie }, body: JSON.stringify(body) });
	assert.ok(answer.ok, `${path} answers ${answer.status}`);
	cookie = answer.headers.getSetCookie().find((value) => value.startsWith('n8n-auth='))?.split(';')[0] ?? cookie;
	return (await answer.json()).data;
}
async function until(what, seconds, ready) {
	for (let i = 0; !(await ready().catch(() => false)); i += 1) {
		assert.ok(i < seconds, `${what} within ${seconds} seconds`);
		await sleep(1000);
	}
}
/** Drag from one point of the page to another. */
async function drag(page, from, by) {
	await page.mouse.move(from.x, from.y);
	await page.mouse.down();
	await page.mouse.move(from.x + by.x, from.y + by.y, { steps: 8 });
	await page.mouse.up();
}

let browser;
try {
	await until('n8n is ready', 180, async () => (await fetch(`${BASE}/healthz/readiness`)).ok);
	const owner = { email: 'owner@example.com', password: `Aa1-${randomBytes(12).toString('base64url')}` };
	await until('n8n takes the owner', 30, async () => (await rest('/rest/owner/setup', { ...owner, firstName: 'Demo', lastName: 'Owner' }), true));
	await rest('/rest/login', { emailOrLdapLoginId: owner.email, password: owner.password });
	const { id } = await rest('/rest/workflows', workflow);
	browser = await chromium.launch({ executablePath: args.chrome });
	mkdirSync(out, { recursive: true });
	for (const theme of ['light', 'dark']) {
		const context = await browser.newContext({ viewport: { width: 1200, height: 840 }, deviceScaleFactor: 2, colorScheme: theme });
		await context.addCookies([{ name: 'n8n-auth', value: cookie.slice('n8n-auth='.length), url: BASE }]);
		await context.addInitScript((value) => localStorage.setItem('n8n-browserId', value), browserId);
		const page = await context.newPage();
		const part = (name, scope = page) => scope.locator(`[data-test-id="${name}"]`);
		await page.goto(`${BASE}/workflow/${id}`);
		await part('canvas-node').first().waitFor({ timeout: 60_000 });
		await sleep(2500);
		await part('execute-workflow-button').first().click();
		// The log panel, taller, on the scan: the photo on the left and the result on the right.
		await part('logs-overview-header').click();
		await part('logs-overview-body').getByRole('treeitem').filter({ hasText: SCAN }).click({ timeout: 30_000 });
		const panel = await part('logs-panel').boundingBox();
		await drag(page, { x: 700, y: panel.y }, { x: 0, y: 440 - panel.y });
		const list = await part('logs-overview').boundingBox();
		await drag(page, { x: list.x + list.width, y: 640 }, { x: 210 - list.width, y: 0 });
		await part('log-details-header').getByRole('button', { name: 'Input', exact: true }).click();
		await part('radio-button-binary', part('log-details-input')).click();
		await part('ndv-view-binary-data', part('log-details-input')).first().click();
		await part('radio-button-schema', part('log-details-output')).click();
		await part('log-details-output').getByText(LINK, { exact: true }).first().waitFor({ timeout: 10_000 });
		// Room for the last node beside the toolbar, then the pointer on an empty part of the canvas.
		await page.mouse.move(500, 360);
		await page.mouse.wheel(45, 0);
		await page.mouse.click(520, 120);
		await page.mouse.move(520, 372);
		await page.getByText('executed successfully').waitFor({ state: 'hidden', timeout: 30_000 });
		await sleep(1500);
		await page.screenshot({ path: join(out, `workflow-${theme}.png`) });
		await context.close();
	}
	console.log(`workflow-light.png and workflow-dark.png are in ${out}`);
} finally {
	await browser?.close();
	server.kill();
	rmSync(photos, { recursive: true, force: true });
}
