// After the upload: is the plugin public on WordPress.org, and is it the plugin built here?
//
//   npm run build && node test/directory.mjs
//
// Reads the public plugin API, the plugin page and the zip that sites install, and compares each
// file of that zip with build/. New versions and pictures can take a few hours to appear.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { readZip } from '../scripts/bytes.mjs';
import { HERE, SLUG } from '../scripts/build.mjs';

const { version } = JSON.parse(readFileSync(join(HERE, 'package.json'), 'utf8'));
const problems = [];
const expect = (condition, text) => {
  console.log(`${condition ? 'ok  ' : 'FAIL'} ${text}`);
  if (!condition) problems.push(text);
};
const get = (url) => fetch(url, { signal: AbortSignal.timeout(60000) });

const api = new URL('https://api.wordpress.org/plugins/info/1.2/');
api.searchParams.set('action', 'plugin_information');
api.searchParams.set('request[slug]', SLUG);
for (const field of ['icons', 'banners', 'screenshots']) api.searchParams.set(`request[fields][${field}]`, '1');
const listed = await (await get(api)).json();
expect(listed.version === version, `the directory lists version ${version} (it says ${listed.version ?? listed.error})`);
expect(Boolean(listed.icons?.['2x']), 'the icon is shown');
expect(Boolean(listed.banners?.low && listed.banners?.high), 'both banners are shown');
expect(Object.keys(listed.screenshots ?? {}).length === 3, 'the three screenshots are shown');

const page = await get(`https://wordpress.org/plugins/${SLUG}/`);
expect(page.status === 200 && page.url.endsWith(`/plugins/${SLUG}/`), 'the plugin page is public');

const download = await get(`https://downloads.wordpress.org/plugin/${SLUG}.${version}.zip`);
expect(download.status === 200, `the zip of ${version} is public`);
if (download.status === 200) {
  const theirs = readZip(Buffer.from(await download.arrayBuffer()));
  const ours = readZip(readFileSync(join(HERE, 'build', `${SLUG}-${version}.zip`)));
  const names = [...theirs.keys()].filter((name) => !name.endsWith('/')).sort();
  expect(names.join() === [...ours.keys()].sort().join()
    && names.every((name) => theirs.get(name).equals(ours.get(name))), 'its files are the ones built here');
}
process.exit(problems.length === 0 ? 0 : 1);
