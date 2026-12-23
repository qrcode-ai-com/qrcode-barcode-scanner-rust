// Replace the pictures of the public Firefox Add-ons page, with a caption in each language.
//
//   node listing/firefox-pictures.mjs            say what would change; needs no key
//   node listing/firefox-pictures.mjs --send     do it, with AMO_JWT_ISSUER and AMO_JWT_SECRET
//
// `web-ext sign --amo-metadata` sends the add-on and its texts, but no picture. This script adds the
// four screenshots of listing/images with the captions of firefox-captions.json, then deletes the
// pictures the page had before. The page is never without a picture: if a step fails, the old ones
// are still there. Only the publisher runs it, and the key stays in the publisher's shell.
//
// API: https://mozilla.github.io/addons-server/topics/api/addons.html#preview-create
import { createHmac, randomUUID } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = dirname(fileURLToPath(import.meta.url));
const ADDON = 'https://addons.mozilla.org/api/v5/addons/addon/qr-code-barcode-scanner/';
const PICTURES = ['screenshot-1-scan-1280x800.png', 'screenshot-2-popup-1280x800.png',
  'screenshot-3-menu-1280x800.png', 'screenshot-4-report-1280x800.png'];
const send = process.argv.includes('--send');
const captions = JSON.parse(readFileSync(join(HERE, 'firefox-captions.json'), 'utf8'));
const { AMO_JWT_ISSUER: issuer, AMO_JWT_SECRET: secret } = process.env;
if (send && !(issuer && secret)) {
  console.error('set AMO_JWT_ISSUER and AMO_JWT_SECRET first');
  process.exit(1);
}

/** A token for one request: the store refuses one it has seen, or one that lives over 5 minutes. */
function token() {
  const part = (value) => Buffer.from(JSON.stringify(value)).toString('base64url');
  const now = Math.floor(Date.now() / 1000);
  const body = `${part({ alg: 'HS256', typ: 'JWT' })}.${
    part({ iss: issuer, jti: randomUUID(), iat: now, exp: now + 60 })}`;
  return `${body}.${createHmac('sha256', secret).update(body).digest('base64url')}`;
}

async function call(method, path, body) {
  const json = body && !(body instanceof FormData);
  const response = await fetch(new URL(path, ADDON), {
    method,
    headers: { ...(send && { authorization: `JWT ${token()}` }),
      ...(json && { 'content-type': 'application/json' }) },
    body: json ? JSON.stringify(body) : body,
    signal: AbortSignal.timeout(60_000),
  });
  if (!response.ok) throw new Error(`${method} ${path}: ${response.status} ${await response.text()}`);
  return response.status === 204 ? null : response.json();
}

const before = (await call('GET', '')).previews;
console.log(`the page shows ${before.length} pictures: ${before.map(({ id }) => id).join(', ')}`);
// The new pictures go after the old ones, which are deleted last.
const first = Math.max(0, ...before.map(({ position }) => (position ?? 0) + 1));
for (const [index, name] of PICTURES.entries()) {
  const bytes = readFileSync(resolve(HERE, 'images', name));
  const caption = Object.fromEntries(Object.entries(captions)
    .map(([language, lines]) => [language, lines[index]]));
  console.log(`${send ? 'adding' : 'would add'} ${name}, ${bytes.length} bytes, ${
    Object.keys(caption).length} captions: ${caption['en-US']}`);
  if (!send) continue;
  const form = new FormData();
  form.set('image', new Blob([bytes], { type: 'image/png' }), name);
  form.set('position', String(first + index));
  const { id } = await call('POST', 'previews/', form);
  await call('PATCH', `previews/${id}/`, { caption });
}
for (const { id } of before) {
  console.log(`${send ? 'deleting' : 'would delete'} picture ${id}`);
  if (send) await call('DELETE', `previews/${id}/`);
}
