// SPDX-License-Identifier: MIT
import { createHash, randomBytes } from 'node:crypto';
import { setTimeout as sleep } from 'node:timers/promises';

const API = 'https://api.canva.com/rest/v1/';
const EXPORT_ORIGIN = 'https://export-download.canva.com';
export const SCOPES = 'design:meta:read design:content:read';
export const randomKey = () => randomBytes(32).toString('base64url');

export class Problem extends Error {
  constructor(status, message) {
    super(message);
    this.status = status;
  }
}

export function authorization({ clientId, redirectUri }, state, verifier) {
  const challenge = createHash('sha256').update(verifier).digest('base64url');
  const url = new URL('https://www.canva.com/api/oauth/authorize');
  url.search = new URLSearchParams({ client_id: clientId, redirect_uri: redirectUri,
    response_type: 'code', scope: SCOPES, state, code_challenge_method: 'S256', code_challenge: challenge });
  return url.href;
}

export function createCanva({ clientId, secret, redirectUri }, fetchImpl = fetch, wait = sleep) {
  const basic = 'Basic ' + Buffer.from(clientId + ':' + secret).toString('base64');
  async function request(path, headers, body) {
    const response = await fetchImpl(API + path, { method: body ? 'POST' : 'GET',
      redirect: 'error', headers, body, signal: AbortSignal.timeout(10000) });
    if (!response.ok) {
      await response.body?.cancel();
      if (response.status === 401) throw new Problem(401, 'Canva authorization expired. Please reconnect.');
      if (response.status === 429) throw new Problem(429, 'Canva is busy. Please try again later.');
      throw new Problem(502, 'Canva could not complete this request. Check the design and try again.');
    }
    return response;
  }
  const credentials = { Authorization: basic, 'Content-Type': 'application/x-www-form-urlencoded' };
  const bearer = (token) => ({ Authorization: 'Bearer ' + token, 'Content-Type': 'application/json' });

  return {
    async exchange(code, verifier) {
      const body = new URLSearchParams({ grant_type: 'authorization_code', redirect_uri: redirectUri,
        code, code_verifier: verifier });
      const response = await (await request('oauth/token', credentials, body)).json();
      if (typeof response.access_token !== 'string' || !response.access_token || !(response.expires_in > 0)) {
        throw new Problem(502, 'Canva returned an incomplete authorization.');
      }
      return { token: response.access_token, revocationToken: response.refresh_token || response.access_token,
        expiresIn: response.expires_in };
    },
    async revoke(token) {
      const response = await request('oauth/revoke', credentials, new URLSearchParams({ token }));
      await response.body?.cancel();
    },
    async designs(token, continuation) {
      const query = new URLSearchParams({ ownership: 'owned', sort_by: 'modified_descending', limit: '25' });
      if (continuation) query.set('continuation', continuation);
      const data = await (await request('designs?' + query, bearer(token))).json();
      if (!Array.isArray(data.items)) throw new Problem(502, 'Canva returned an incomplete design list.');
      return { items: data.items.filter((item) => typeof item.id === 'string' && /^[A-Za-z0-9_-]+$/.test(item.id))
        .map(({ id, title }) => ({ id, title: title || 'Untitled design' })), next: data.continuation };
    },
    async exportFirstPage(token, design, jobs) {
      const headers = bearer(token);
      const body = JSON.stringify({ design_id: design, format: { type: 'png', pages: [1] } });
      const previousJob = jobs.get(design);
      const response = previousJob ? await request('exports/' + previousJob, headers) : await request('exports', headers, body);
      let { job } = await response.json();
      const jobId = previousJob || job?.id;
      if (typeof jobId === 'string' && /^[\w-]+$/.test(jobId)) {
        jobs.set(design, jobId);
        for (let attempt = 0; job?.status === 'in_progress' && attempt < 8; attempt++) {
          await wait(Math.min(1000 * (attempt + 1), 4000));
          ({ job } = await (await request('exports/' + jobId, headers)).json());
        }
      }
      if (job?.status === 'in_progress' && jobs.has(design)) {
        throw new Problem(504, 'Canva is still processing. Select the same design again to resume this export.');
      }
      if (job?.status !== 'success' || job.urls?.length !== 1) {
        jobs.delete(design);
        throw new Problem(422, 'Canva could not export page 1 as PNG. Choose a design that supports PNG export.');
      }
      const url = new URL(job.urls[0]);
      if (url.origin !== EXPORT_ORIGIN || url.username || url.password) {
        throw new Problem(502, 'Canva returned an unrecognized export location.');
      }
      const png = await fetchImpl(url.href, { redirect: 'error', credentials: 'omit', signal: AbortSignal.timeout(15000) });
      const limit = 8 * 1024 * 1024;
      if (!png.ok || !png.body) throw new Problem(502, 'Could not download the exported image.');
      if (Number(png.headers.get('content-length')) > limit) {
        await png.body.cancel();
        throw new Problem(413, 'The exported PNG exceeds 8 MiB.');
      }
      const chunks = [];
      let size = 0;
      for await (const chunk of png.body) {
        size += chunk.length;
        if (size > limit) throw new Problem(413, 'The exported PNG exceeds 8 MiB.');
        chunks.push(chunk);
      }
      jobs.delete(design);
      return Buffer.concat(chunks, size);
    },
  };
}
