// The pictures the browser tests scan, written into one folder outside the checkout: a QR code
// and a Code 128 barcode together, each one alone, a white image, and a text file named .png.
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { inflateSync } from 'node:zlib';
import { encodePng } from '../scripts/bytes.mjs';
import { ROOT, stageFixture } from './page-contract.mjs';

export const QR = ['qr_code', 'https://qrc-ai.com/76xMa'];
export const CODE128 = ['code128', 'STOCK-4827'];

/** The pixels of an 8-bit RGB or RGBA PNG without interlacing, as RGBA. */
export function decodePng(png) {
  const width = png.readUInt32BE(16);
  const height = png.readUInt32BE(20);
  const [depth, colour, , , interlace] = png.subarray(24, 29);
  const channels = { 2: 3, 6: 4 }[colour];
  if (depth !== 8 || !channels || interlace !== 0) throw new Error('an unexpected kind of PNG');
  const parts = [];
  for (let at = 8; at < png.length;) {
    const length = png.readUInt32BE(at);
    if (png.toString('latin1', at + 4, at + 8) === 'IDAT') {
      parts.push(png.subarray(at + 8, at + 8 + length));
    }
    at += 12 + length;
  }
  const raw = inflateSync(Buffer.concat(parts));
  const stride = width * channels;
  const rows = Buffer.alloc(stride * height);
  const paeth = (a, b, c) => {
    const [pa, pb, pc] = [Math.abs(b - c), Math.abs(a - c), Math.abs(a + b - 2 * c)];
    if (pa <= pb && pa <= pc) return a;
    return pb <= pc ? b : c;
  };
  for (let y = 0; y < height; y += 1) {
    const filter = raw[y * (stride + 1)];
    for (let x = 0; x < stride; x += 1) {
      const left = x >= channels ? rows[y * stride + x - channels] : 0;
      const up = y > 0 ? rows[(y - 1) * stride + x] : 0;
      const corner = x >= channels && y > 0 ? rows[(y - 1) * stride + x - channels] : 0;
      const guess = [0, left, up, (left + up) >> 1, paeth(left, up, corner)][filter];
      rows[y * stride + x] = raw[y * (stride + 1) + 1 + x] + guess;
    }
  }
  const rgba = new Uint8Array(width * height * 4).fill(255);
  for (let pixel = 0; pixel < width * height; pixel += 1) {
    for (let channel = 0; channel < channels; channel += 1) {
      rgba[pixel * 4 + channel] = rows[pixel * channels + channel];
    }
  }
  return { width, height, rgba };
}

/** The part of a picture from column `left` to its right edge. */
function rightOf(png, left) {
  const { width, height, rgba } = decodePng(png);
  const kept = width - left;
  const out = new Uint8Array(kept * height * 4);
  for (let y = 0; y < height; y += 1) {
    out.set(rgba.subarray((y * width + left) * 4, (y + 1) * width * 4), y * kept * 4);
  }
  return encodePng(kept, height, out);
}

/** Writes the five pictures under `directory`; each one's path, and the codes it holds. */
export function stagePictures(directory) {
  const mixed = stageFixture(directory);
  const write = (name, bytes) => {
    const path = join(directory, name);
    writeFileSync(path, bytes);
    return path;
  };
  return {
    mixed: { path: mixed, codes: [CODE128, QR] },
    // The mixed fixture holds the barcode on its left and the QR code on its right, from
    // column 664; its white gap starts at 497.
    qr: { path: write('qr-code.png', rightOf(readFileSync(mixed), 580)), codes: [QR] },
    code128: {
      path: write('code-128.png',
        readFileSync(join(ROOT, 'fixtures', 'symbology', 'code128-stock-4827.png'))),
      codes: [CODE128],
    },
    blank: {
      path: write('blank.png', encodePng(64, 64, new Uint8Array(64 * 64 * 4).fill(255))),
      codes: [],
    },
    notImage: { path: write('notes.png', 'this is text, not an image\n'), codes: null },
  };
}
