// SPDX-License-Identifier: MIT
// A read-only npm registry for one package that is not public yet. It serves the packed source of
// integrations/mcp under its real name and version, and sends every other request to npmjs.org with
// a redirect, so the client configurations of the plugin run their exact `npx` command before the
// adapter is published.
//
//   node rehearsal-registry.mjs PACKAGE_DIR OUT
//
// It packs PACKAGE_DIR into OUT, listens on a free port of 127.0.0.1, prints its address as one
// line on stdout and runs until it is stopped. It accepts no write.
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdir, readFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { join, resolve } from 'node:path';

const [source, out, ...rest] = process.argv.slice(2);
if (!source || !out || rest.length) {
  console.error('usage: node rehearsal-registry.mjs PACKAGE_DIR OUT');
  process.exit(2);
}
await mkdir(out, { recursive: true });
const packed = spawnSync('npm', ['pack', '--json', '--ignore-scripts', '--pack-destination', resolve(out)], { cwd: resolve(source), encoding: 'utf8' });
if (packed.status !== 0) throw new Error(`npm pack failed: ${packed.stderr.slice(-800)}`);
const { filename } = JSON.parse(packed.stdout)[0];
const archive = await readFile(join(out, filename));
const manifest = JSON.parse(await readFile(join(source, 'package.json'), 'utf8'));
const { name, version } = manifest;
const tarballPath = `/${name}/-/${filename}`;

const server = createServer((request, response) => {
  if (request.method !== 'GET' && request.method !== 'HEAD') {
    response.writeHead(405).end();
    return;
  }
  const send = (type, body) => {
    response.writeHead(200, { 'content-type': type, 'content-length': body.length });
    response.end(request.method === 'HEAD' ? undefined : body);
  };
  const path = decodeURIComponent(new URL(request.url, 'http://127.0.0.1').pathname);
  if (path === tarballPath) return send('application/octet-stream', archive);
  if (path === `/${name}`) {
    const dist = {
      tarball: `http://127.0.0.1:${server.address().port}${tarballPath}`,
      integrity: `sha512-${createHash('sha512').update(archive).digest('base64')}`,
      shasum: createHash('sha1').update(archive).digest('hex'),
    };
    const document = { _id: name, name, 'dist-tags': { latest: version }, versions: { [version]: { ...manifest, _id: `${name}@${version}`, dist } } };
    return send('application/json', Buffer.from(JSON.stringify(document)));
  }
  response.writeHead(302, { location: `https://registry.npmjs.org${request.url}` }).end();
});
server.listen(0, '127.0.0.1', () => console.log(`http://127.0.0.1:${server.address().port}/`));
