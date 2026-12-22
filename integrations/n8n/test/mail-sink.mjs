// SPDX-License-Identifier: MIT
// A mail server for order-check-in-n8n.mjs only: it accepts every message and writes it, as sent,
// to FOLDER/1.eml, 2.eml and so on. It delivers nothing.
//
//   node mail-sink.mjs FOLDER
import { readdirSync, renameSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:net';
import { join } from 'node:path';

const folder = process.argv[2];
let count = readdirSync(folder).length;

createServer((socket) => {
	let buffer = '', message = null;
	const say = (line) => socket.write(`${line}\r\n`);
	const command = (line) => {
		const verb = line.slice(0, 4).toUpperCase();
		if (verb === 'DATA') { message = ''; return say('354 end with a line that holds one dot'); }
		if (verb === 'QUIT') { say('221 bye'); return socket.end(); }
		return say('250 ok');
	};
	socket.setEncoding('latin1');
	socket.on('error', () => {});
	socket.on('data', (chunk) => {
		buffer += chunk;
		for (let end; (end = buffer.indexOf('\r\n')) >= 0;) {
			const line = buffer.slice(0, end);
			buffer = buffer.slice(end + 2);
			if (message === null) { command(line); continue; }
			if (line !== '.') { message += `${line.startsWith('..') ? line.slice(1) : line}\r\n`; continue; }
			// Written under another name first, so that a reader never sees half a message.
			const file = join(folder, `${++count}.eml`);
			writeFileSync(`${file}.part`, message, 'latin1');
			renameSync(`${file}.part`, file);
			message = null;
			say('250 kept');
		}
	});
	say('220 mail-sink');
}).listen(2525);
