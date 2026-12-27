// After a production build: the built entry must accept every JupyterLab that package.json accepts.
//
// JupyterLab gives an extension its own packages when the page loads. The entry the builder writes,
// static/remoteEntry.<hash>.js, names each one with the range the extension asks for, and the
// browser console warns "Unsatisfied version" when the running JupyterLab is outside it. Left to
// itself, @jupyter/builder takes the ranges of the JupyterLab it was released with and ignores
// `dependencies`: the entry of version 0.1.7 asked for ^4.6.6 where package.json said ^4.0.0.
// `jupyterlab.sharedPackages` in package.json states the range for the entry too. This script reads
// the entry that was built and stops the build when a range is not the one of `dependencies`.
import { readdirSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const SHARED = /shareKey:"([^"]+)",import:([^,]+),requiredVersion:(?:"([^"]*)"|[^,]+),strictVersion:([^,]+),singleton:([^,]+)/g;
const isOn = (value) => value === '!0' || value === 'true';

/** The packages the text of a built entry takes from JupyterLab, with what it asks for each. */
export const sharedPackages = (entry) => [...entry.matchAll(SHARED)].map(([, name, copy, range, strict, singleton]) => (
  { name, range: range ?? null, bundled: copy !== 'null', strict: isOn(strict), singleton: isOn(singleton) }));

/** Every way the built entry departs from the `dependencies` of package.json; empty when it holds. */
export function problems(entry, dependencies) {
  const shared = new Map(sharedPackages(entry).map((row) => [row.name, row]));
  const expected = Object.entries(dependencies).filter(([name]) => /^@(jupyterlab|lumino)\//.test(name));
  const found = [];
  for (const [name, range] of expected) {
    const row = shared.get(name);
    if (!row) found.push(`${name} is not taken from JupyterLab`);
    else if (row.range !== range) found.push(`${name} asks for ${row.range}, package.json accepts ${range}: set jupyterlab.sharedPackages["${name}"].requiredVersion`);
    else if (row.bundled || row.strict || !row.singleton) found.push(`${name} is not the one copy JupyterLab gives: ${JSON.stringify(row)}`);
  }
  for (const name of shared.keys()) if (!dependencies[name]) found.push(`${name} is asked for, and package.json does not name it`);
  if (expected.length === 0) found.push('package.json names no package of JupyterLab');
  return found;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const root = join(dirname(fileURLToPath(import.meta.url)), '..');
  const { dependencies, jupyterlab } = JSON.parse(readFileSync(join(root, 'package.json'), 'utf8'));
  const folder = join(root, jupyterlab.outputDir, 'static');
  const entries = readdirSync(folder).filter((name) => /^remoteEntry\..+\.js$/.test(name));
  const text = entries.map((name) => readFileSync(join(folder, name), 'utf8')).join('\n');
  const found = entries.length === 1 ? problems(text, dependencies) : [`the build holds ${entries.length} remoteEntry files, expected 1`];
  for (const problem of found) console.error(`shared-versions: ${problem}`);
  if (found.length > 0) process.exit(1);
  console.log(`shared-versions: ${entries[0]} accepts ${sharedPackages(text).map(({ name, range }) => `${name} ${range}`).join(', ')}`);
}
