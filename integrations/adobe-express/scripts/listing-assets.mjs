// SPDX-License-Identifier: MIT
// Export the actual Adobe Express screenshots. Keep test harness images out of the store.
import { createHash } from 'node:crypto';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { imageFormat } from '../src/image.js';

const root = fileURLToPath(new URL('..', import.meta.url));
const option = (key, fallback) => {
  const index = process.argv.indexOf(key);
  return resolve(index < 0 ? fallback : process.argv[index + 1]);
};
const out = option('--out', join(root, 'build', 'listing'));
const shots = option('--shots', join(root, 'listing'));
const logosOnly = process.argv.includes('--logos-only');

function dimensions(bytes) {
  const format = imageFormat(bytes);
  if (format === 'png') return [bytes.readUInt32BE(16), bytes.readUInt32BE(20)];
  if (format === 'jpeg') {
    // Baseline or progressive SOF, before the first scan.
    let pos = 2;
    while (pos + 9 < bytes.length && bytes[pos] === 0xff) {
      const type = bytes[pos + 1];
      const length = bytes.readUInt16BE(pos + 2);
      if (type === 0xda || length < 2 || pos + length + 2 > bytes.length) break;
      if ((type === 0xc0 || type === 0xc2) && length >= 8) {
        return [bytes.readUInt16BE(pos + 7), bytes.readUInt16BE(pos + 5)];
      }
      pos += 2 + length;
    }
  }
  throw new Error('Expected a PNG or a baseline or progressive JPEG');
}

const inputs = [
  [join(root, 'listing'), 'icon-144.png', 144, 144],
  [join(root, 'listing'), 'qrcode-ai-publisher-250.png', 250, 250],
];
if (!logosOnly) inputs.push([shots, '01-Alta-Mar.jpg', 1360, 800], [shots, '02-Melo.jpg', 1360, 800]);
const receipt = {};
const files = inputs.map(([directory, name, w, h]) => {
  const bytes = readFileSync(join(directory, name));
  const [width, height] = dimensions(bytes);
  if (width !== w || height !== h) throw new Error(`${name} must be ${w} x ${h}`);
  receipt[name] = { width, height, bytes: bytes.length,
    sha256: createHash('sha256').update(bytes).digest('hex') };
  return [name, bytes];
});
mkdirSync(out, { recursive: true });
for (const [name, bytes] of files) writeFileSync(join(out, name), bytes);
const report = logosOnly ? 'listing-logos.json' : 'listing-assets.json';
writeFileSync(join(out, report), JSON.stringify(receipt, null, 2) + '\n');
