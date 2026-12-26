// SPDX-License-Identifier: MIT
// Build the extension folder that the VSIX holds: two bundles, the published WASM module, its
// license material, the icon and a README the marketplaces accept. Usage: node scripts/build.mjs [out]
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { chmodSync, copyFileSync, mkdirSync, readFileSync, readdirSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { dirname, join, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { build } from 'esbuild';
import { languageFiles } from './languages.mjs';
import { marketplaceReadme } from './marketplace-readme.mjs';

const here = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const stage = resolve(process.argv[2] ?? join(here, 'out', 'stage'));
// The stage folder is emptied first, so it may only be a build folder of this package or a
// folder under the system's temporary directory.
const inside = (folder) => stage.startsWith(`${resolve(folder)}${sep}`);
assert.ok(inside(join(here, 'out')) || inside(realpathSync(tmpdir())) || inside(tmpdir()),
  `Build into ${join(here, 'out')} or a temporary folder, not ${stage}`);

const manifest = JSON.parse(readFileSync(join(here, 'package.json'), 'utf8'));
const engineName = '@qrcode-ai-com/qrcode-barcode-scanner-wasm';
const require = createRequire(join(here, 'package.json'));
const enginePackage = dirname(require.resolve(`${engineName}/package.json`));
const engine = JSON.parse(readFileSync(join(enginePackage, 'package.json'), 'utf8'));
// The pin is exact, and the installed package must be that version under its published license.
assert.equal(engine.version, manifest.devDependencies[engineName], 'The installed engine is not the pinned version');
assert.equal(engine.license, 'MIT AND Apache-2.0 AND ISC', 'Engine license changed: review the bundle notices before building');
const buildInfo = JSON.parse(readFileSync(join(enginePackage, 'build-info.json'), 'utf8'));
const wasm = readFileSync(join(enginePackage, buildInfo.wasm.path));
const sha256 = (bytes) => createHash('sha256').update(bytes).digest('hex');
assert.equal(sha256(wasm), buildInfo.wasm.sha256, 'The WASM module does not match its build record');
const engineLicense = readFileSync(join(enginePackage, 'LICENSE'), 'utf8');
assert.match(engineLicense, /^MIT License\n/, 'The engine package no longer ships the MIT text');

rmSync(stage, { recursive: true, force: true });
mkdirSync(join(stage, 'dist', 'engine'), { recursive: true });
mkdirSync(join(stage, 'images'), { recursive: true });
mkdirSync(join(stage, 'l10n'), { recursive: true });

const common = {
  bundle: true,
  format: 'cjs',
  platform: 'node',
  // The oldest extension host this manifest accepts (VS Code 1.74) runs Node 16.
  target: 'node16',
  legalComments: 'eof',
  logLevel: 'warning',
  // The package's fetch loader reads import.meta.url; this bundle only calls initSync.
  define: { 'import.meta.url': 'undefined' },
};
await build({ ...common, entryPoints: [join(here, 'src', 'extension.mjs')], outfile: join(stage, 'dist', 'extension.js'), external: ['vscode'] });
await build({ ...common, entryPoints: [join(here, 'src', 'worker.mjs')], outfile: join(stage, 'dist', 'worker.js') });

writeFileSync(join(stage, 'dist', 'qrcode-barcode-scanner_bg.wasm'), wasm);
for (const file of ['build-info.json', 'LICENSE', 'LICENSE-APACHE-2.0', 'NOTICE', 'THIRD-PARTY.md']) {
  copyFileSync(join(enginePackage, file), join(stage, 'dist', 'engine', file));
}
// Text from the checkout gets LF lines: a Windows checkout may hold CRLF, and the VSIX must not
// depend on where it was built.
const text = (path) => readFileSync(path, 'utf8').replace(/\r\n/g, '\n');
writeFileSync(join(stage, 'package.json'), text(join(here, 'package.json')));
writeFileSync(join(stage, 'CHANGELOG.md'), text(join(here, 'CHANGELOG.md')));
copyFileSync(join(here, 'images', 'icon.png'), join(stage, 'images', 'icon.png'));
// The texts in each language: the manifest's beside package.json, the program's in l10n/.
for (const file of languageFiles(here)) writeFileSync(join(stage, ...file.split('/')), text(join(here, ...file.split('/'))));
writeFileSync(join(stage, 'README.md'), marketplaceReadme(text(join(here, 'README.md'))));

const mit = text(join(here, 'LICENSE'));
writeFileSync(join(stage, 'LICENSE.md'), `# Licenses of this extension

This extension holds its own code, under the MIT License, and the scanner engine it bundles, under
\`MIT AND Apache-2.0 AND ISC\`: MIT for the engine's project-authored source, Apache-2.0 for the GS1 Barcode
Syntax Dictionary it holds, the tables and checks generated or rewritten from it, and the parts of
its reader derived from rxing, a Rust port of ZXing. Its search for QR Code grids derives from
rqrr and quirc, under the MIT and ISC licenses. Those parts keep their original copyright and
license notices.

## The extension's own code: MIT

The extension's own code, bundled in \`dist/extension.js\` and \`dist/worker.js\`, is available
under the MIT License:

\`\`\`text
${mit.trim()}
\`\`\`

## The bundled scanner engine: MIT AND Apache-2.0 AND ISC

\`dist/qrcode-barcode-scanner_bg.wasm\` and the JavaScript glue bundled in \`dist/worker.js\` are the
published npm package \`${engineName}@${engine.version}\`, distributed under \`MIT AND Apache-2.0 AND ISC\`. Its
source is revision \`${buildInfo.source_revision}\` of
https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust (tag \`v${engine.version}\`);
\`dist/engine/build-info.json\` records how the module was built and its SHA-256. The package's
MIT license file is \`dist/engine/LICENSE\`, its Apache-2.0 text is \`dist/engine/LICENSE-APACHE-2.0\`,
and its notices are the GS1 \`dist/engine/NOTICE\` and \`dist/engine/THIRD-PARTY.md\`; keep them with
any copy. Its MIT license text follows.

\`\`\`text
${engineLicense.trim()}
\`\`\`
`);

// The VSIX keeps each file's mode: the same on every machine, whatever its umask.
const normalize = (folder) => {
  for (const entry of readdirSync(folder, { withFileTypes: true })) {
    const path = join(folder, entry.name);
    if (entry.isDirectory()) {
      chmodSync(path, 0o755);
      normalize(path);
    } else {
      chmodSync(path, 0o644);
    }
  }
};
normalize(stage);

console.log(JSON.stringify({ stage, engine: `${engineName}@${engine.version}`, wasmSha256: buildInfo.wasm.sha256, sourceRevision: buildInfo.source_revision }));
