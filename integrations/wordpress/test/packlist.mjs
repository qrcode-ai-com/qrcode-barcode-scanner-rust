// Pack a plugin with `wp-scripts plugin-zip` through npm-packlist, and write what it packed.
//
//   node test/packlist.mjs [--glob MAJOR] [--out FILE]
//   node test/packlist.mjs --compare BASELINE.json CANDIDATE.json [--names-only]
//
// When a plugin's package.json has a `files` field, `wp-scripts plugin-zip` takes its file list
// from npm-packlist 3, which depends on glob 7. No glob 7 release fixes GHSA-c6wh-w8c3-cv3g, so
// package.json overrides glob with glob 14 for npm-packlist only. glob 14 no longer exports the
// callback function that npm-packlist's asynchronous walk calls, but plugin-zip only calls
// packlist.sync(), which calls glob.sync(). npm-packlist reads each path that glob returns and
// also turns it into an ignore rule, so a path that glob 14 writes differently (with `\` on
// Windows, for one) could change what the zip holds.
//
// This folder's build writes its own zip (scripts/build.mjs) and its package.json has no `files`
// field, so nothing here reaches npm-packlist. This test does. It writes a plugin with a `files`
// field into a new folder: the plugin's sources, the engine package, and files that the list or
// an ignore rule leaves out. It runs the installed `wp-scripts plugin-zip` there and writes a
// manifest: the glob version npm-packlist loads, the files plugin-zip added as it printed them,
// and each zip entry with its size and SHA-256. --glob fails when npm-packlist loads another
// glob major. --compare exits 1 when two manifests differ in their added files or their entries,
// order included; --names-only compares names alone, for manifests from different systems, whose
// checkouts may not have the same line endings.
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import {
  cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync,
} from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { readZip } from '../scripts/bytes.mjs';

const HERE = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const SLUG = 'qrcode-barcode-scanner';
const SCRIPTS = join(HERE, 'node_modules', '@wordpress', 'scripts');
const ENGINE = join(HERE, 'node_modules', '@qrcode-ai-com', 'qrcode-barcode-scanner-wasm');
const sha256 = (bytes) => createHash('sha256').update(bytes).digest('hex');

// The forms a plugin's list takes: a file, a root glob, folders with and without a slash, a
// recursive glob, an extension glob whose case differs from a file's, and a negation.
export const FILES = [
  '*.php',
  'readme.txt',
  'includes/',
  'assets/scanner',
  'assets/vendor/**',
  'assets/icons/*.png',
  'src',
  '!src/**/*.test.js',
  'build',
];

// Files beside the plugin's sources, for the list to take or to leave out. With a list,
// npm-packlist reads no ignore file at the root, so the ignore rule sits in a listed folder.
const EXTRA = {
  'uninstall.php': "<?php\ndefined( 'WP_UNINSTALL_PLUGIN' ) || exit;\n",
  'build/scanner/index.js': '(() => {})();\n',
  'build/scanner/index.asset.php': "<?php return array( 'dependencies' => array() );\n",
  'assets/icons/Icon.PNG': Buffer.from([0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]),
  'assets/icons/icon.svg': '<svg xmlns="http://www.w3.org/2000/svg"/>\n',
  'assets/scanner/.npmignore': '*.log\n',
  'assets/scanner/debug.log': 'left out by .npmignore\n',
  'src/scanner/index.test.js': 'left out by the negation\n',
  'docs/notes.md': 'not in the list\n',
  'node_modules/left-pad/index.js': 'not a bundled dependency\n',
};

function fail(message) {
  throw new Error(`packlist: ${message}`);
}

function argument(name) {
  const index = process.argv.indexOf(name);
  return index >= 0 ? process.argv[index + 1] : undefined;
}

/** The glob that npm-packlist loads when plugin-zip loads npm-packlist: its version. */
export function packlistGlob(scripts = SCRIPTS) {
  const fromZip = createRequire(join(scripts, 'scripts', 'plugin-zip.js'));
  const fromPacklist = createRequire(fromZip.resolve('npm-packlist'));
  // glob 14's entry point sits in dist/commonjs, beside a package.json that has no name.
  let directory = dirname(fromPacklist.resolve('glob'));
  for (;;) {
    const manifest = join(directory, 'package.json');
    if (existsSync(manifest)) {
      const { name, version } = JSON.parse(readFileSync(manifest, 'utf8'));
      if (name === 'glob') return version;
    }
    if (dirname(directory) === directory) fail('no package.json of glob above its entry point');
    directory = dirname(directory);
  }
}

/** Writes into DIR a plugin whose package.json has a `files` field. */
export function writePlugin(dir) {
  cpSync(join(HERE, 'plugin'), dir, { recursive: true });
  cpSync(ENGINE, join(dir, 'assets', 'vendor', 'qrcode-barcode-scanner-wasm'), { recursive: true });
  cpSync(join(HERE, 'LICENSE'), join(dir, 'LICENSE'));
  for (const [name, content] of Object.entries(EXTRA)) {
    mkdirSync(dirname(join(dir, name)), { recursive: true });
    writeFileSync(join(dir, name), content);
  }
  const own = JSON.parse(readFileSync(join(HERE, 'package.json'), 'utf8'));
  const manifest = { name: SLUG, version: own.version, private: true, files: FILES };
  writeFileSync(join(dir, 'package.json'), `${JSON.stringify(manifest, null, 2)}\n`);
}

/** Runs the installed `wp-scripts plugin-zip` in DIR: the files it added, as it printed them. */
export function pluginZip(dir, scripts = SCRIPTS) {
  const output = execFileSync(process.execPath,
    [join(scripts, 'bin', 'wp-scripts.js'), 'plugin-zip'],
    { cwd: dir, encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] });
  // Without a `files` field plugin-zip uses fast-glob, and npm-packlist would not run at all.
  if (!output.includes('Using the `files` field')) fail('plugin-zip did not use the `files` field');
  return [...output.matchAll(/^ {2}Adding `(.*)`\.$/gm)].map((match) => match[1]);
}

/** Packs the plugin once and describes the result. */
export function pack() {
  const glob = packlistGlob();
  const dir = mkdtempSync(join(tmpdir(), 'qrbs-packlist-'));
  try {
    writePlugin(dir);
    const added = pluginZip(dir);
    const zip = readZip(readFileSync(join(dir, `${SLUG}.zip`)));
    const entries = [...zip].map(([name, bytes]) => (
      { name, bytes: bytes.length, sha256: sha256(bytes) }));
    return {
      schema: 'qrscan-wordpress-packlist/1',
      platform: process.platform,
      node: process.version,
      glob,
      added,
      entries,
    };
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

/** The differences between two manifests, one line each; none when they agree. */
export function compare(baseline, candidate, { namesOnly = false } = {}) {
  const entry = (item) => (namesOnly ? item.name : `${item.name}  ${item.bytes}  ${item.sha256}`);
  const differences = [];
  for (const [field, view] of [['added', (item) => item], ['entries', entry]]) {
    const before = baseline[field].map(view);
    const after = candidate[field].map(view);
    for (const item of before.filter((one) => !after.includes(one))) {
      differences.push(`${field}: only in the baseline: ${item}`);
    }
    for (const item of after.filter((one) => !before.includes(one))) {
      differences.push(`${field}: only in the candidate: ${item}`);
    }
    if (before.length !== after.length) {
      differences.push(`${field}: ${before.length} in baseline, ${after.length} in candidate`);
    } else if (before.some((item, index) => item !== after[index])) {
      differences.push(`${field}: the same items in another order`);
    }
  }
  return differences;
}

// Run as a script, also through a symbolic link (macOS puts temporary folders behind one).
const entry = process.argv[1] ? realpathSync(process.argv[1]) : null;
if (entry === realpathSync(fileURLToPath(import.meta.url))) {
  try {
    const index = process.argv.indexOf('--compare');
    if (index >= 0) {
      const [baseline, candidate] = process.argv.slice(index + 1, index + 3)
        .map((file) => JSON.parse(readFileSync(file, 'utf8')));
      const differences = compare(baseline, candidate,
        { namesOnly: process.argv.includes('--names-only') });
      for (const line of differences) console.log(line);
      const side = (manifest) => `${manifest.platform} glob ${manifest.glob}`;
      console.log(`${differences.length ? 'DIFFERENT' : 'same'}  `
        + `${side(baseline)}, ${side(candidate)}: `
        + `${candidate.added.length} files added, ${candidate.entries.length} entries`);
      process.exit(differences.length ? 1 : 0);
    }
    const manifest = pack();
    const expected = argument('--glob');
    if (expected && manifest.glob.split('.')[0] !== expected) {
      fail(`npm-packlist loads glob ${manifest.glob}, not glob ${expected}`);
    }
    const out = argument('--out');
    if (out) writeFileSync(out, `${JSON.stringify(manifest, null, 2)}\n`);
    for (const item of manifest.entries) {
      console.log(`${item.sha256}  ${item.bytes}\t${item.name}`);
    }
    console.log(`npm-packlist with glob ${manifest.glob} on ${manifest.platform}: `
      + `${manifest.added.length} files added, ${manifest.entries.length} entries`);
  } catch (error) {
    console.error(error.message);
    process.exit(1);
  }
}
