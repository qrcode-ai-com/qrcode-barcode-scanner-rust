// SPDX-License-Identifier: MIT
// What Adobe Express gives for a page that was not opened since the document was loaded: a
// rendition of the same width and height, drawn from reduced copies of the images on the page.
// Thin bars blur, and nothing in the size of the rendition tells it from a sharp one.
import { inflateSync } from 'node:zlib';
import { encodePng } from '../scripts/png.mjs';

/** The RGB pixels of an 8-bit RGB PNG without interlacing, such as the ones in fixtures/. */
function decodeRgb(png) {
  const [width, height] = [png.readUInt32BE(16), png.readUInt32BE(20)];
  if (png[24] !== 8 || png[25] !== 2 || png[28] !== 0) throw new Error('not an 8-bit RGB PNG');
  const data = [];
  for (let at = 8; at < png.length; at += png.readUInt32BE(at) + 12) {
    if (png.toString('latin1', at + 4, at + 8) === 'IDAT') data.push(png.subarray(at + 8, at + 8 + png.readUInt32BE(at)));
  }
  const rows = inflateSync(Buffer.concat(data));
  const stride = width * 3;
  const pixels = new Uint8Array(stride * height);
  for (let y = 0; y < height; y += 1) {
    const filter = rows[y * (stride + 1)];
    for (let x = 0; x < stride; x += 1) {
      const left = x < 3 ? 0 : pixels[y * stride + x - 3];
      const up = y === 0 ? 0 : pixels[(y - 1) * stride + x];
      const corner = x < 3 || y === 0 ? 0 : pixels[(y - 1) * stride + x - 3];
      const near = [left, up, corner].map((value) => Math.abs(left + up - corner - value));
      const paeth = near[0] <= near[1] && near[0] <= near[2] ? left : near[1] <= near[2] ? up : corner;
      pixels[y * stride + x] = rows[y * (stride + 1) + 1 + x] + [0, left, up, (left + up) >> 1, paeth][filter];
    }
  }
  return { width, height, pixels };
}

/** `png` drawn again at its own size from a copy `factor` times smaller. */
export function reducedPng(png, factor) {
  const { width, height, pixels } = decodeRgb(png);
  const [columns, lines] = [Math.ceil(width / factor), Math.ceil(height / factor)];
  const small = new Float64Array(columns * lines);
  for (let line = 0; line < lines; line += 1) {
    for (let column = 0; column < columns; column += 1) {
      let [sum, count] = [0, 0];
      for (let y = line * factor; y < Math.min(height, (line + 1) * factor); y += 1) {
        for (let x = column * factor; x < Math.min(width, (column + 1) * factor); x += 1) {
          sum += pixels[(y * width + x) * 3 + 1];
          count += 1;
        }
      }
      small[line * columns + column] = sum / count;
    }
  }
  // Each pixel is mixed from the four nearest ones of the small copy.
  const place = (value, last) => {
    const at = Math.min(last, Math.max(0, (value + 0.5) / factor - 0.5));
    return [Math.floor(at), Math.min(last, Math.floor(at) + 1), at - Math.floor(at)];
  };
  const rgba = new Uint8Array(width * height * 4).fill(255);
  for (let y = 0; y < height; y += 1) {
    const [top, bottom, down] = place(y, lines - 1);
    for (let x = 0; x < width; x += 1) {
      const [left, right, across] = place(x, columns - 1);
      const mix = (line) => small[line * columns + left] * (1 - across) + small[line * columns + right] * across;
      rgba.fill(Math.round(mix(top) * (1 - down) + mix(bottom) * down), (y * width + x) * 4, (y * width + x) * 4 + 3);
    }
  }
  return encodePng(width, height, rgba);
}
