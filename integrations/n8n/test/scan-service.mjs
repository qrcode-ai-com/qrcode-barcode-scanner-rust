// SPDX-License-Identifier: MIT
// A stand-in for the HTTP service of distribution/http, for template-in-n8n.mjs only: the same
// answers on the two routes the built-in-nodes template uses, on the WebAssembly engine installed
// with the community node. `budget` is this stand-in's own parameter, to get a scan cut in time.
//
//   node scan-service.mjs ENGINE_FOLDER
import { readFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

const folder = process.argv[2];
const manifest = JSON.parse(readFileSync(join(folder, 'package.json'), 'utf8'));
const engine = await import(pathToFileURL(join(folder, 'qrcode-barcode-scanner.js')).href);
engine.initSync({ module: readFileSync(join(folder, 'qrcode-barcode-scanner_bg.wasm')) });

createServer(async (request, response) => {
	const { pathname, searchParams } = new URL(request.url, 'http://127.0.0.1');
	const answer = (status, body) => response.writeHead(status, { 'content-type': 'application/json' }).end(JSON.stringify(body));
	if (pathname === '/healthz') return answer(200, { status: 'ok', engine: manifest.version });
	const parts = [];
	for await (const part of request) parts.push(part);
	try {
		answer(200, engine.scan_image(Buffer.concat(parts), searchParams.get('mode'), 4096, 16_000_000, Number(searchParams.get('budget') ?? 0)));
	} catch (error) {
		const message = String(error?.message ?? error);
		answer(422, { error: { code: /\[(QRS-\d{3})\]/.exec(message)?.[1] ?? 'QRS-000', message } });
	}
}).listen(8080, '127.0.0.1');
