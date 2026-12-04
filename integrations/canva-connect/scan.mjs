// SPDX-License-Identifier: MIT
import { execFile } from 'node:child_process';
import { mkdtemp, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { promisify } from 'node:util';
import { Problem } from './canva.mjs';

const run = promisify(execFile);
const signature = Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]);
export async function scanPng(png, binary = 'qrscan') {
  if (png.length < 33 || !png.subarray(0, 8).equals(signature) ||
      png.readUInt32BE(8) !== 13 || png.toString('ascii', 12, 16) !== 'IHDR') {
    throw new Problem(422, 'The export did not contain a valid PNG.');
  }
  const width = png.readUInt32BE(16);
  const height = png.readUInt32BE(20);
  if (!width || !height || width > 4096 || height > 4096 || width * height > 16_000_000) {
    throw new Problem(413, 'The export exceeds 4096 pixels per side or 16 megapixels.');
  }
  const dir = await mkdtemp(join(tmpdir(), 'qrscan-canva-'));
  try {
    const image = join(dir, 'page.png');
    await writeFile(image, png, { mode: 0o600 });
    const options = { timeout: 10000, killSignal: 'SIGKILL', maxBuffer: 2 * 1024 * 1024,
      env: { PATH: process.env.PATH, SystemRoot: process.env.SystemRoot } };
    let stdout;
    try {
      ({ stdout } = await run(binary, ['--profile', 'fast', '--budget-ms', '4000', image], options));
    } catch (error) {
      // The CLI emits a normal JSON report and exits 1 when no code was found.
      if (error.code !== 1) throw new Problem(503, 'The scanner could not finish this export.');
      stdout = error.stdout;
    }
    const report = JSON.parse(stdout);
    return { detections: report.detections.map(({ symbology, content }) => ({ symbology, text: content.text })),
      budgetExhausted: report.trace.budget_exhausted === true };
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
}
