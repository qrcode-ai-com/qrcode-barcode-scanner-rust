// The store artwork is separate from the installable Joomla package.
// Normal checks need only Node. Regeneration uses ImageMagick 7 and the approved 512 px mark.
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { copyFileSync, mkdirSync, readFileSync, realpathSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
export const ASSETS = resolve(here, '..', 'listing-assets');
export const SCREENSHOTS = ['module-visitor.png', 'module-settings.png'];
const master = join(here, 'qr-code-ai-512.png');
const target = join(ASSETS, 'icon-256x256.png');
const masterHash = '97469c90140c94dc621d3cbfc0df4d0841b35648b2fe77044fecd214a7465af1';
const exportHash = '9731000a9cc22c128fc3e92158a0687b911669293a270749f41350c855ca6102';

function checked(bytes, expected, name) {
  const actual = createHash('sha256').update(bytes).digest('hex');
  if (actual !== expected) throw new Error(`${name}: expected SHA-256 ${expected}, got ${actual}`);
  return bytes;
}

/** Check the approved artwork without depending on the machine's PNG encoder. */
export function checkIcon() {
  checked(readFileSync(master), masterHash, master);
  return checked(readFileSync(target), exportHash, target);
}

const entry = process.argv[1] ? realpathSync(process.argv[1]) : null;
if (entry === fileURLToPath(import.meta.url)) {
  const shots = process.argv.indexOf('--screenshots');
  if (process.argv.includes('--check')) {
    checkIcon();
    console.log('Verified the QR Code AI master and Joomla listing icon');
  } else if (shots >= 0) {
    checkIcon();
    const source = process.argv[shots + 1];
    if (!source) throw new Error('--screenshots needs a directory');
    for (const name of SCREENSHOTS) copyFileSync(join(source, name), join(ASSETS, name));
  } else {
    checked(readFileSync(master), masterHash, master);
    const png = execFileSync('magick', [master, '-filter', 'Lanczos', '-resize', '256x256', '-strip', 'PNG32:-']);
    mkdirSync(ASSETS, { recursive: true });
    writeFileSync(target, checked(png, exportHash, 'ImageMagick export (reference version 7.1.2-29)'));
    console.log(`Wrote ${target}`);
  }
}
