// SPDX-License-Identifier: MIT
import { readFileSync } from 'node:fs';
import { decodePng, encodePng } from './png.mjs';

const asset = (name) => readFileSync(new URL(`../media/icons/${name}`, import.meta.url));

/** Keep the approved browser-store exports byte-for-byte, including their transparent corners. */
export function listingIcons() {
  return Object.fromEntries([48, 96, 192].map((size) => {
    const name = `icon-${size}.png`;
    const bytes = asset(name);
    const { width, height } = decodePng(bytes);
    if (width !== size || height !== size) throw new Error(`${name} is ${width} x ${height}`);
    return [name, bytes];
  }));
}

/** Tint the same palm silhouette for opposite Photoshop themes without changing its alpha. */
export function panelIcons() {
  const files = new Map();
  for (const [theme, ink] of [['dark', 232], ['light', 75]]) {
    for (const size of [23, 46]) {
      const { width, height, rgba } = decodePng(asset(`mask-${size}.png`));
      if (width !== size || height !== size) throw new Error(`Invalid ${size}px panel mask`);
      for (let i = 0; i < rgba.length; i += 4) {
        if (rgba[i + 3]) rgba.fill(ink, i, i + 3);
      }
      files.set(`icons/${theme}${size === 46 ? '@2x' : ''}.png`, encodePng(size, size, rgba));
    }
  }
  return files;
}
