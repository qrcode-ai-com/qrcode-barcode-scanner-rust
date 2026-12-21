// The folder to upload to the plugin's SVN repository on WordPress.org, made from the built zip:
//
//   npm run build && node scripts/svn-tree.mjs [--out build/svn]
//
//   trunk/            the files of the zip, without its top folder
//   tags/<version>/   the same files: the release that sites install
//   assets/           directory-assets/: icons, banners, screenshots, blueprints/blueprint.json
//
// The zip is inspected first. scripts/publish-svn.sh uploads the folder.
import {
  cpSync, existsSync, mkdirSync, readFileSync, readdirSync, realpathSync, rmSync, writeFileSync,
} from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { readZip } from './bytes.mjs';
import { HERE, SLUG } from './build.mjs';
import { ASSETS, assetProblems } from './directory-assets.mjs';
import { inspectPlugin } from './inspect.mjs';

const { version } = JSON.parse(readFileSync(join(HERE, 'package.json'), 'utf8'));

/** Writes trunk/, tags/<version>/ and assets/ in `out`; returns the file names of each part. */
export function svnTree(zip, out) {
  const files = readZip(readFileSync(zip));
  const problems = [...inspectPlugin(files), ...assetProblems()];
  if (problems.length > 0) throw new Error(problems.join('\n'));
  for (const part of ['trunk', 'tags', 'assets']) rmSync(join(out, part), { recursive: true, force: true });
  const names = [...files.keys()].map((name) => name.slice(SLUG.length + 1)).sort();
  for (const name of names) {
    for (const part of ['trunk', join('tags', version)]) {
      const path = join(out, part, name);
      mkdirSync(dirname(path), { recursive: true });
      writeFileSync(path, files.get(`${SLUG}/${name}`));
    }
  }
  cpSync(ASSETS, join(out, 'assets'), { recursive: true, filter: (path) => !path.endsWith('.DS_Store') });
  const assets = readdirSync(join(out, 'assets'), { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => join(entry.parentPath, entry.name).slice(join(out, 'assets').length + 1)).sort();
  return { trunk: names, assets };
}

const entry = process.argv[1] ? realpathSync(process.argv[1]) : null;
if (entry === realpathSync(fileURLToPath(import.meta.url))) {
  const index = process.argv.indexOf('--out');
  const out = resolve(index >= 0 ? process.argv[index + 1] : join(HERE, 'build', 'svn'));
  const zip = join(HERE, 'build', `${SLUG}-${version}.zip`);
  if (!existsSync(zip)) throw new Error('run `npm run build` first');
  const tree = svnTree(zip, out);
  console.log(`${out}\n  trunk/ and tags/${version}/: ${tree.trunk.length} files each\n  assets/: ${tree.assets.join(', ')}`);
}
