// SPDX-License-Identifier: MIT
import { createServer } from 'node:http';
import { pathToFileURL } from 'node:url';
import { authorization, createCanva, Problem, randomKey } from './canva.mjs';
import { scanPng } from './scan.mjs';

const escape = (text) => String(text).replace(/[&<>"']/g, (c) =>
  ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]);

const headers = { 'Cache-Control': 'no-store', 'Referrer-Policy': 'no-referrer', 'X-Content-Type-Options': 'nosniff',
  'Content-Security-Policy': "default-src 'none'; style-src 'unsafe-inline'; form-action 'self' https://www.canva.com; frame-ancestors 'none'; base-uri 'none'" };
function page(title, content, status = 200) {
  const html = '<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">'
    + '<title>' + escape(title) + ' · QR Code AI</title><style>body{font:1rem/1.5 Inter,system-ui,sans-serif;max-width:42rem;margin:auto;padding:2rem 1rem;color:#17233c}button{font:inherit;padding:.45rem .8rem;cursor:pointer}li{margin:.65rem 0}code{overflow-wrap:anywhere;white-space:pre-wrap}</style>'
    + '<main><h1>' + escape(title) + '</h1>' + content + '</main></html>';
  return new Response(html, { status, headers: { ...headers, 'Content-Type': 'text/html; charset=utf-8' } });
}
const form = (action, label) => '<form method="post" action="' + action + '"><button>' + escape(label) + '</button></form>';
const redirect = (location, cookie) => new Response(null, { status: 303, headers: { ...headers, Location: location,
  ...(cookie ? { 'Set-Cookie': cookie } : {}) } });

export function configuration(env) {
  const url = new URL(env.PUBLIC_ORIGIN);
  const local = url.protocol === 'http:' && ['localhost', '127.0.0.1', '[::1]'].includes(url.hostname);
  if ((!local && url.protocol !== 'https:') || url.username || url.password || url.pathname !== '/' || url.search || url.hash) {
    throw new Error('PUBLIC_ORIGIN must be an HTTPS origin or a loopback HTTP origin.');
  }
  if (!env.CANVA_CLIENT_ID || !env.CANVA_CLIENT_SECRET) throw new Error('Set CANVA_CLIENT_ID and CANVA_CLIENT_SECRET.');
  return { origin: url.origin, clientId: env.CANVA_CLIENT_ID, secret: env.CANVA_CLIENT_SECRET,
    redirectUri: url.origin + '/oauth/callback', secure: !local };
}

export function createApp(config, { canva = createCanva(config), scan = scanPng, now = Date.now } = {}) {
  const sessions = new Map();
  let activeScans = 0;
  const name = config.secure ? '__Host-qrscan' : 'qrscan_local';
  const cookie = (id, age) => name + '=' + id + '; Path=/; HttpOnly; SameSite=Lax; Max-Age=' + age
    + (config.secure ? '; Secure' : '');
  function prune() {
    for (const [id, session] of sessions) if (session.expires <= now()) sessions.delete(id);
  }
  // Release idle credentials even when there are no new requests.
  const cleanup = setInterval(prune, 30000);
  cleanup.unref();

  async function handle(request) {
    prune();
    const id = (request.headers.get('cookie') || '').split(/;\s*/).find((part) => part.startsWith(name + '='))?.slice(name.length + 1);
    const session = sessions.get(id);
    const { pathname, searchParams } = new URL(request.url);
    const method = request.method;
    try {
      if (method === 'POST' && request.headers.get('origin') !== config.origin) {
        throw new Problem(403, 'Reopen this page to continue.');
      }
      if (method === 'GET' && pathname === '/' && !session?.token) {
        return page('Scan a Canva design', '<p>Choose a design you own. This server downloads page 1 as a PNG and reads its QR codes and barcodes.</p>' + form('/connect', 'Connect to Canva'));
      }
      if (method === 'POST' && pathname === '/connect') {
        if (session?.token) return redirect('/');
        if (session) sessions.delete(id);
        if (sessions.size >= 256) throw new Problem(503, 'All sessions are in use. Try again later.');
        const key = randomKey();
        const state = randomKey();
        const verifier = randomKey();
        sessions.set(key, { state, verifier, expires: now() + 300000 });
        return redirect(authorization(config, state, verifier), cookie(key, 300));
      }
      if (method === 'GET' && pathname === '/oauth/callback') {
        if (!session?.state || searchParams.getAll('state').length !== 1 || searchParams.get('state') !== session.state) {
          throw new Problem(400, 'This sign-in link has expired or belongs to a different browser.');
        }
        sessions.delete(id); // Consume before exchanging; even a concurrent callback cannot reuse it.
        if (searchParams.has('error') || searchParams.getAll('code').length !== 1 || !searchParams.get('code')) {
          throw new Problem(400, 'Authorization was cancelled or incomplete.');
        }
        const { token, revocationToken, expiresIn } = await canva.exchange(searchParams.get('code'), session.verifier);
        const age = Math.min(900, expiresIn);
        const key = randomKey();
        sessions.set(key, { token, revocationToken, expires: now() + age * 1000, list: null, jobs: new Map(), busy: false });
        return redirect('/', cookie(key, age));
      }
      if (!session?.token) throw new Problem(401, 'Connect to Canva to choose your designs.');
      if (method === 'POST' && pathname === '/disconnect') {
        sessions.delete(id);
        try {
          await canva.revoke(session.revocationToken);
          return redirect('/', cookie('', 0));
        } catch {
          const ended = page('Session ended', '<p>Canva could not confirm token revocation. You can disconnect this app in your Canva account settings.</p><a href="/">Start again</a>', 502);
          ended.headers.set('Set-Cookie', cookie('', 0));
          return ended;
        }
      }
      if (method === 'POST' && pathname === '/first') {
        session.list = null;
        return redirect('/');
      }
      const next = method === 'POST' && pathname === '/next';
      if ((method === 'GET' && pathname === '/') || next) {
        if (next && !session.list?.next) throw new Problem(400, 'There are no more designs on this page.');
        if (!session.list || next) {
          session.list = { ...await canva.designs(session.token, next ? session.list.next : undefined), first: !next };
        }
        if (next) return redirect('/');
        const list = session.list.items.map(({ id: design, title }) => '<li>' + form('/scan/' + design, title) + '</li>').join('');
        return page('Your Canva designs', (list ? '<p>Choose a design to scan page 1.</p><ul>' + list + '</ul>' : '<p>No owned designs found.</p>')
          + (session.list.first ? '' : form('/first', 'First designs'))
          + (session.list.next ? form('/next', 'More designs') : '') + form('/disconnect', 'Disconnect Canva'));
      }
      const design = pathname.match(/^\/scan\/([A-Za-z0-9_-]+)$/)?.[1];
      if (method !== 'POST' || !design) throw new Problem(404, 'Page not found.');
      const item = session.list?.items.find(({ id: candidate }) => candidate === design);
      if (!item) throw new Problem(403, 'Choose a design from your own design list.');
      if (session.busy || activeScans >= 2) throw new Problem(429, 'A scan is running. Please try again shortly.');
      session.busy = true;
      activeScans++;
      try {
        const png = await canva.exportFirstPage(session.token, design, session.jobs);
        if (sessions.get(id) !== session || session.expires <= now()) throw new Problem(401, 'Session ended.');
        const report = await scan(png);
        if (sessions.get(id) !== session || session.expires <= now()) throw new Problem(401, 'Session ended.');
        const rows = report.detections.map(({ symbology, text }) => '<li><strong>' + escape(symbology) + '</strong> <code>' + escape(text) + '</code></li>').join('');
        return page(item.title + ' · page 1', (rows ? '<ul>' + rows + '</ul>' : '<p>No codes found on this page.</p>')
          + (report.budgetExhausted ? '<p>The scan reached its time limit. There may be more codes.</p>' : '') + '<a href="/">Choose another design</a>');
      } finally {
        session.busy = false;
        activeScans--;
      }
    } catch (error) {
      const known = error instanceof Problem;
      if (known && error.status === 401) sessions.delete(id);
      return page('Canva scanner', '<p>' + escape(known ? error.message : 'The service could not complete this request.') + '</p><a href="/">Return to designs</a>',
        known ? error.status : 502);
    }
  }
  return { handle, close: () => { clearInterval(cleanup); sessions.clear(); } };
}

export function httpServer(config, app = createApp(config)) {
  const server = createServer({ headersTimeout: 10000, requestTimeout: 15000 }, async (req, res) => {
    req.resume(); // No route reads request bodies.
    try {
      if (req.headers.host !== new URL(config.origin).host || !req.url.startsWith('/') || req.url.startsWith('//')) {
        throw new Error('Invalid host or request target');
      }
      const response = await app.handle(new Request(config.origin + req.url, { method: req.method, headers: req.headers }));
      res.writeHead(response.status, Object.fromEntries(response.headers));
      res.end(await response.text());
    } catch {
      res.writeHead(400, headers).end();
    }
  });
  server.on('close', app.close);
  return server;
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  const server = httpServer(configuration(process.env));
  server.on('error', (error) => {
    console.error('Cannot start the Canva scanner:', error.code);
    process.exitCode = 1;
  });
  server.listen(Number(process.env.PORT || 3000), '127.0.0.1', () => console.log('Canva scanner listening on loopback.'));
}
