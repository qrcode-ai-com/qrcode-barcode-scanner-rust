// SPDX-License-Identifier: MIT
// A PNG writer for the test images: 8-bit RGBA or 1-bit gray, one IDAT, no filter.
import { crc32, deflateSync } from 'node:zlib';

function chunk(type, data) {
  const body = Buffer.concat([Buffer.from(type, 'latin1'), data]);
  const length = Buffer.alloc(4);
  length.writeUInt32BE(data.length);
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(body));
  return Buffer.concat([length, body, crc]);
}

function encode(width, height, [depth, colour], rows, level) {
  const header = Buffer.alloc(13);
  header.writeUInt32BE(width, 0);
  header.writeUInt32BE(height, 4);
  header.set([depth, colour, 0, 0, 0], 8);
  return Buffer.concat([Buffer.from([0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]),
    chunk('IHDR', header), chunk('IDAT', deflateSync(rows, { level })), chunk('IEND', Buffer.alloc(0))]);
}

/** PNG bytes of a `width` x `height` image from its RGBA pixels. */
export function encodePng(width, height, rgba) {
  const rows = Buffer.alloc((width * 4 + 1) * height);
  for (let y = 0; y < height; y += 1) {
    rows.set(rgba.subarray(y * width * 4, (y + 1) * width * 4), y * (width * 4 + 1) + 1);
  }
  return encode(width, height, [8, 6], rows, 9);
}

/** A black and white PNG of any size, white unless `fill(byteIndex)` gives each byte of 8 pixels. */
export function encodeBitPng(width, height, fill = () => 0xFF) {
  const stride = Math.ceil(width / 8);
  const rows = Buffer.alloc((stride + 1) * height);
  for (let y = 0; y < height; y += 1) {
    for (let x = 0; x < stride; x += 1) rows[y * (stride + 1) + 1 + x] = fill(y * stride + x);
  }
  return encode(width, height, [1, 0], rows, 1);
}

/** Black and white noise, always the same: an image the full profile works on for many seconds. */
export function noisePng(width, height) {
  let seed = 1;
  return encodeBitPng(width, height, () => {
    seed = (Math.imul(seed, 1103515245) + 12345) >>> 0;
    return (seed >>> 16) & 0xFF;
  });
}
