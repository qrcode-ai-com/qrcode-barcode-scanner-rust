// The range of JupyterLab versions the built extension accepts: what scripts/shared-versions.mjs
// reads in the entry the builder writes, and what it refuses. `npm run build:prod` runs that script
// on each build; here it reads the ranges of version 0.1.7 as PyPI serves it, and changed ones.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

import { problems, sharedPackages } from '../scripts/shared-versions.mjs';

const { dependencies, jupyterlab } = JSON.parse(readFileSync(new URL('../package.json', import.meta.url), 'utf8'));
const OWN = Object.entries(dependencies).filter(([name]) => !name.startsWith('@qrcode-ai-com/'));
const row = (name, range, { copy = 'null', strict = '!1', singleton = '!0' } = {}) => `{shareScope:"default",shareKey:"${name}",`
  + `import:${copy},requiredVersion:"${range}",strictVersion:${strict},singleton:${singleton},eager:!1,fallback:void 0,treeShakingMode:null}`;
const entry = (rows) => `R.consumesLoadingData={moduleIdToConsumeDataMapping:{${rows.map((text, index) => `${index + 1}:${text}`).join(',')}},initialConsumes:[]}`;
const built = entry(OWN.map(([name, range]) => row(name, range)));

test('package.json states one range for each package of JupyterLab, for npm and for the entry', () => {
  assert.equal(OWN.length, 6);
  assert.deepEqual(jupyterlab.sharedPackages, Object.fromEntries(OWN.map(([name, range]) => [name, { requiredVersion: range }])));
});

test('an entry with the ranges of package.json is accepted', () => {
  assert.deepEqual(sharedPackages(built).map(({ name, range }) => [name, range]), OWN);
  assert.deepEqual(problems(built, dependencies), []);
});

test('the entry of version 0.1.7 is refused: it asked for the JupyterLab of the builder', () => {
  const published = entry([row('@jupyterlab/launcher', '^4.6.6'), row('@jupyterlab/application', '^4.6.6'), row('@jupyterlab/apputils', '^4.7.6'),
    row('@lumino/widgets', '^2.3.1-alpha.1'), row('@jupyterlab/ui-components', '^4.6.6'), row('@jupyterlab/filebrowser', '^4.6.6')]);
  const found = problems(published, dependencies);
  assert.equal(found.length, 6);
  assert.equal(found[1], '@jupyterlab/apputils asks for ^4.7.6, package.json accepts ^4.0.0: set jupyterlab.sharedPackages["@jupyterlab/apputils"].requiredVersion');
});

test('one narrowed range, a missing package, a copy of its own and an unread entry are refused', () => {
  const [[name, range], ...others] = OWN;
  const rest = others.map(([other, accepted]) => row(other, accepted));
  assert.match(problems(entry([row(name, '^4.0.1'), ...rest]), dependencies).join(), /application asks for \^4\.0\.1, package\.json accepts \^4\.0\.0/);
  assert.match(problems(entry(rest), dependencies).join(), /application is not taken from JupyterLab/);
  for (const changed of [{ copy: '"x"' }, { strict: '!0' }, { singleton: '!1' }]) {
    assert.match(problems(entry([row(name, range, changed), ...rest]), dependencies).join(), /application is not the one copy JupyterLab gives/);
  }
  assert.match(problems(entry([row('@jupyterlab/notebook', '^4.0.0'), row(name, range), ...rest]), dependencies).join(), /notebook is asked for/);
  assert.equal(problems('', dependencies).length, 6);
});
