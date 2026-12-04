// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { duplexPair } from 'node:stream';
import { createCanva, SCOPES } from './canva.mjs';
import { configuration, createApp, httpServer } from './server.mjs';
import { scanPng } from './scan.mjs';

const origin = 'https://scanner.example';
const config = configuration({ PUBLIC_ORIGIN: origin, CANVA_CLIENT_ID: 'test-client', CANVA_CLIENT_SECRET: 'test-secret' });
const label = await readFile(new URL('../../fixtures/symbology/mixed-code128-qr.png', import.meta.url));
const hosted = 'https://export-download.canva.com/fixture.png?signature=temporary';

function fixture(t, options = {}) {
  const calls = [];
  let time = 0;
  let challenge;
  const provider = async (target, init) => {
    const url = new URL(target);
    calls.push(url.pathname);
    if (url.href === hosted) {
      assert.equal(init.redirect, 'error');
      assert.equal(new Headers(init.headers).has('Authorization'), false);
      return new Response(options.png || label);
    }
    assert.equal(url.origin, 'https://api.canva.com');
    assert.equal(init.redirect, 'error');
    const headers = new Headers(init.headers);
    if (url.pathname.endsWith('/oauth/token')) {
      assert.equal(headers.get('Authorization'), 'Basic ' + Buffer.from('test-client:test-secret').toString('base64'));
      assert.equal(init.body.get('code'), 'one-time-code');
      assert.equal(init.body.get('redirect_uri'), config.redirectUri);
      assert.equal(createHash('sha256').update(init.body.get('code_verifier')).digest('base64url'), challenge);
      return Response.json({ access_token: 'test-access-token', refresh_token: 'test-refresh-token', expires_in: 10000 });
    }
    if (url.pathname.endsWith('/oauth/revoke')) {
      assert.equal(init.body.get('token'), 'test-refresh-token');
      return new Response(null, { status: options.revokeStatus ?? 200 });
    }
    assert.equal(headers.get('Authorization'), 'Bearer test-access-token');
    if (url.pathname.endsWith('/designs')) {
      assert.equal(url.searchParams.get('ownership'), 'owned');
      const more = url.searchParams.get('continuation') === 'more';
      return Response.json({ items: [{ id: more ? 'B' : 'A', title: 'Packaging <draft>' }], ...(more ? {} : {continuation: 'more'}) });
    }
    if (url.pathname.endsWith('/exports')) {
      assert.deepEqual(JSON.parse(init.body), { design_id: 'A', format: { type: 'png', pages: [1] } });
      if (options.exportStatus) return new Response(null, { status: options.exportStatus });
      return Response.json({ job: { id: 'real-job-shape', status: 'in_progress' } });
    }
    assert.equal(url.pathname, '/rest/v1/exports/real-job-shape');
    return Response.json({ job: options.job || { status: 'success', urls: [hosted] } });
  };
  const app = createApp(config, { canva: createCanva(config, provider, async () => {}), now: () => time,
    scan: options.scan || scanPng });
  t.after(app.close);
  const send = async (method, path, cookie, requestOrigin = origin) => {
    const headers = { origin: requestOrigin };
    if (cookie) headers.cookie = cookie;
    return app.handle(new Request(origin + path, { method, headers }));
  };
  const connect = async () => {
    const start = await send('POST', '/connect');
    assert.equal(start.status, 303);
    const url = new URL(start.headers.get('location'));
    assert.equal(url.origin, 'https://www.canva.com');
    assert.equal(url.searchParams.get('scope'), SCOPES);
    assert.equal(url.searchParams.get('code_challenge_method'), 'S256');
    challenge = url.searchParams.get('code_challenge');
    const cookie = start.headers.get('set-cookie');
    assert.match(cookie, /^__Host-qrscan=.*; Path=\/; HttpOnly; SameSite=Lax; Max-Age=300; Secure$/);
    return { pending: cookie.split(';')[0], callback: '/oauth/callback?code=one-time-code&state=' + url.searchParams.get('state') };
  };
  const login = async () => {
    const { pending, callback } = await connect();
    const response = await send('GET', callback, pending);
    assert.equal(response.status, 303);
    const cookie = response.headers.get('set-cookie').split(';')[0];
    assert.notEqual(cookie, pending);
    await send('GET', '/', cookie);
    return { cookie, pending, callback };
  };
  return { send, connect, login, calls, advance: (ms) => { time += ms; } };
}

test('authorize, select own design, export page, decode the real PNG and disconnect', async (t) => {
  const f = fixture(t);
  const { cookie, pending, callback } = await f.login();
  assert.equal((await f.send('GET', callback, pending)).status, 400);
  const listing = await f.send('GET', '/', cookie);
  assert.match(await listing.text(), /Packaging &lt;draft&gt;/);
  const result = await f.send('POST', '/scan/A', cookie);
  assert.equal(result.status, 200);
  assert.equal(result.headers.get('cache-control'), 'no-store');
  const html = await result.text();
  assert.match(html, /code128<\/strong> <code>STOCK-4827/);
  assert.match(html, /qr_code<\/strong> <code>https:\/\/qrc-ai.com\/76xMa/);
  assert.doesNotMatch(html, /test-(access|refresh|secret)|signature=|href="https:\/\/qrc-ai/);
  assert.equal((await f.send('POST', '/disconnect', cookie)).status, 303);
  assert.equal((await f.send('POST', '/scan/A', cookie)).status, 401);
  assert.ok(f.calls.includes('/rest/v1/oauth/revoke'));
});

test('rejects crossed origins, unbound state, provider denial, expired sessions and unlisted designs', async (t) => {
  const f = fixture(t);
  assert.equal((await f.send('POST', '/connect', undefined, 'https://other.example')).status, 403);
  const { pending, callback } = await f.connect();
  assert.equal((await f.send('GET', callback)).status, 400);
  assert.equal((await f.send('GET', callback + '&state=other', pending)).status, 400);
  assert.equal((await f.send('GET', callback + '&error=access_denied', pending)).status, 400);
  assert.equal((await f.send('GET', callback, pending)).status, 400);
  const { cookie } = await f.login();
  assert.equal((await f.send('POST', '/scan/shared', cookie)).status, 403);
  assert.equal((await f.send('POST', '/next', cookie)).status, 303);
  assert.equal((await f.send('POST', '/scan/A', cookie)).status, 403);
  assert.equal((await f.send('POST', '/next', cookie)).status, 400);
  assert.equal((await f.send('POST', '/first', cookie)).status, 303);
  assert.match(await (await f.send('GET', '/', cookie)).text(), /action="\/scan\/A"/);
  f.advance(901000);
  assert.equal((await f.send('POST', '/scan/B', cookie)).status, 401);
  assert.equal(f.calls.includes('/rest/v1/exports'), false);
});

test('handles export throttling, failure, timeout and unsafe export destinations before download', async (t) => {
  for (const [options, status] of [
    [{ exportStatus: 429 }, 429],
    [{ job: { status: 'failed' } }, 422],
    [{ job: { id: 'real-job-shape', status: 'in_progress' } }, 504],
    [{ job: { status: 'success', urls: ['https://outside.example/image'] } }, 502],
    [{ job: { status: 'success', urls: ['https://user@export-download.canva.com/image'] } }, 502],
  ]) {
    const f = fixture(t, options);
    const { cookie } = await f.login();
    assert.equal((await f.send('POST', '/scan/A', cookie)).status, status);
    assert.equal(f.calls.includes('/fixture.png'), false);
  }
});

test('limits PNG bytes and dimensions, refuses damaged files and handles disconnect failures', async (t) => {
  for (const [png, status] of [[Buffer.from('not a PNG'), 422], [Buffer.alloc(8 * 1024 * 1024 + 1), 413]]) {
    const f = fixture(t, { png });
    const { cookie } = await f.login();
    assert.equal((await f.send('POST', '/scan/A', cookie)).status, status);
  }
  const huge = Buffer.from(label);
  huge.writeUInt32BE(5000, 16);
  await assert.rejects(() => scanPng(huge), { status: 413 });
  const f = fixture(t, { revokeStatus: 500 });
  const { cookie } = await f.login();
  const response = await f.send('POST', '/disconnect', cookie);
  assert.equal(response.status, 502);
  assert.match(response.headers.get('set-cookie'), /Max-Age=0/);
  assert.equal((await f.send('POST', '/scan/A', cookie)).status, 401);
});

test('blocks concurrent scans and escapes decoded text', async (t) => {
  let started;
  let finish;
  const ready = new Promise((resolve) => { started = resolve; });
  const paused = new Promise((resolve) => { finish = resolve; });
  const f = fixture(t, { scan: async () => {
    started();
    await paused;
    return { detections: [{ symbology: 'qr_code', text: '<example>' }] };
  } });
  const { cookie } = await f.login();
  const scan = f.send('POST', '/scan/A', cookie);
  await ready;
  assert.equal((await f.send('POST', '/scan/A', cookie)).status, 429);
  finish();
  assert.match(await (await scan).text(), /<code>&lt;example&gt;<\/code>/);
});

test('rejects non-HTTPS production origins and missing credentials', () => {
  assert.throws(() => configuration({ PUBLIC_ORIGIN: 'http://example.org' }));
  assert.throws(() => configuration({ PUBLIC_ORIGIN: 'https://example.org' }));
  assert.equal(configuration({ PUBLIC_ORIGIN: 'http://127.0.0.1:3000', CANVA_CLIENT_ID: 'a', CANVA_CLIENT_SECRET: 'b' }).secure, false);
});

test('resumes a slow export job instead of spending quota on a second export', async (t) => {
  const options = { job: { id: 'real-job-shape', status: 'in_progress' } };
  const f = fixture(t, options);
  const { cookie } = await f.login();
  assert.equal((await f.send('POST', '/scan/A', cookie)).status, 504);
  options.job = { id: 'real-job-shape', status: 'success', urls: [hosted] };
  assert.equal((await f.send('POST', '/scan/A', cookie)).status, 200);
  assert.equal(f.calls.filter((path) => path === '/rest/v1/exports').length, 1);
});

test('exercises the HTTP server and OAuth redirect over a socket pair without network access', async (t) => {
  const server = httpServer(config);
  t.after(() => server.close());
  const wire = async (method, path, host) => {
    const [client, peer] = duplexPair();
    server.emit('connection', peer);
    client.write(method + ' ' + path + ' HTTP/1.1\r\nHost: ' + host + '\r\nOrigin: ' + origin + '\r\nConnection: close\r\nContent-Length: 0\r\n\r\n');
    const parts = [];
    for await (const part of client) parts.push(part);
    return Buffer.concat(parts).toString();
  };
  assert.match(await wire('GET', '/', 'scanner.example'), /Connect to Canva/);
  const login = await wire('POST', '/connect', 'scanner.example');
  assert.match(login, /^HTTP\/1.1 303/);
  assert.match(login, /location: https:\/\/www.canva.com\/api\/oauth\/authorize/i);
  assert.match(login, /set-cookie: __Host-qrscan=/i);
  assert.match(await wire('GET', '/', 'different.example'), /^HTTP\/1.1 400/);
});
