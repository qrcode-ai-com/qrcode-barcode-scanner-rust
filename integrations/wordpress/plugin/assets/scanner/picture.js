// Where the codes are on the picture the visitor sees. Plain functions with no DOM, so the unit
// tests run them in Node. The engine measures codes on the stored pixels and does not apply the
// EXIF orientation of a photo, while a browser shows the photo upright: these functions read the
// orientation and move each measured point to the place the browser shows it.
import { sniffType } from './results.js';

// The EXIF orientation of a JPEG, from the first of its Exif segments: 1 to 8, 1 when it has none.
function exifOrientation(view, start, end) {
  if (view.getUint32(start) !== 0x45786966 || view.getUint16(start + 4) !== 0) return null;
  const tiff = start + 6;
  const little = view.getUint16(tiff) === 0x4949;
  const directory = tiff + view.getUint32(tiff + 4, little);
  const entries = view.getUint16(directory, little);
  for (let index = 0; index < entries; index += 1) {
    const entry = directory + 2 + index * 12;
    if (entry + 12 > end) break;
    if (view.getUint16(entry, little) === 0x0112) {
      const value = view.getUint16(entry + 8, little);
      return value >= 1 && value <= 8 ? value : 1;
    }
  }
  return 1;
}

function jpegFrame(view) {
  let orientation = null;
  let offset = 2;
  while (view.getUint8(offset) === 0xFF) {
    const marker = view.getUint8(offset + 1);
    if (marker === 0xFF) { offset += 1; continue; }
    const length = view.getUint16(offset + 2);
    const start = offset + 4;
    // A start of frame holds the size: C0 to CF, less the tables C4 and CC and the extension C8.
    if (marker >= 0xC0 && marker <= 0xCF && ![0xC4, 0xC8, 0xCC].includes(marker)) {
      return { width: view.getUint16(start + 3), height: view.getUint16(start + 1),
        orientation: orientation ?? 1 };
    }
    if (marker === 0xE1 && length >= 16) orientation ??= exifOrientation(view, start, offset + 2 + length);
    offset += 2 + length;
  }
  return null;
}

function webpFrame(view) {
  const kind = view.getUint32(12);
  let width = view.getUint16(26, true) & 0x3FFF;
  let height = view.getUint16(28, true) & 0x3FFF;
  if (kind === 0x56503858) { // VP8X
    width = (view.getUint32(24, true) & 0xFFFFFF) + 1;
    height = (view.getUint32(26, true) >>> 8) + 1;
  } else if (kind === 0x5650384C) { // VP8L
    const bits = view.getUint32(21, true);
    width = (bits & 0x3FFF) + 1;
    height = ((bits >>> 14) & 0x3FFF) + 1;
  }
  return { width, height, orientation: 1 };
}

/**
 * The stored size of an image and the EXIF orientation a browser applies when it shows a JPEG:
 * { width, height, orientation }, or null when the header does not say.
 */
export function imageFrame(bytes) {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  let frame = null;
  try {
    const type = sniffType(bytes);
    if (type === 'image/png') frame = { width: view.getUint32(16), height: view.getUint32(20), orientation: 1 };
    if (type === 'image/gif') frame = { width: view.getUint16(6, true), height: view.getUint16(8, true), orientation: 1 };
    if (type === 'image/webp') frame = webpFrame(view);
    if (type === 'image/jpeg') frame = jpegFrame(view);
  } catch { return null; } // The header is cut.
  return frame && frame.width > 0 && frame.height > 0 ? frame : null;
}

/** The size of the image as a browser shows it. */
export function shownSize({ width, height, orientation }) {
  return orientation >= 5 ? { width: height, height: width } : { width, height };
}

/** A point of the stored pixels, where a browser shows it. */
export function shownPoint({ width, height, orientation }, { x, y }) {
  switch (orientation) {
    case 2: return [width - x, y];
    case 3: return [width - x, height - y];
    case 4: return [x, height - y];
    case 5: return [y, x];
    case 6: return [height - y, x];
    case 7: return [height - y, width - x];
    case 8: return [y, width - x];
    default: return [x, y];
  }
}

// How far from a code its outline stands, in shares of the code's own side. A scanner needs the
// empty margin around a code: with a line on its edge, a phone cannot read the picture on a screen.
const CLEAR = 0.08;

/** The four corners of a code, each moved outwards along the two sides that meet there. */
function standClear(corners) {
  return corners.map((corner, index) => corner.map((value, axis) =>
    value + CLEAR * (2 * value - corners[(index + 1) % 4][axis] - corners[(index + 3) % 4][axis])));
}

/**
 * The shapes to draw over the shown image: one per printed copy of each code the engine measured,
 * as { index, points }, index being the row of the code. Four points are an outline just around the
 * code. Two are the ends of the scan line that crossed a linear barcode: the engine measures no
 * height, so none is drawn. A code without a measure has no shape.
 */
export function codeShapes(report, frame) {
  const shapes = [];
  const detections = report && Array.isArray(report.detections) ? report.detections : [];
  for (const [index, detection] of detections.entries()) {
    for (const { geometry } of detection.occurrences ?? []) {
      const points = geometry && Array.isArray(geometry.points) ? geometry.points : [];
      const size = { quad: 4, segment: 2 }[geometry?.kind];
      if (points.length !== size || !points.every(({ x, y }) => Number.isFinite(x) && Number.isFinite(y))) continue;
      const shown = points.map((point) => shownPoint(frame, point));
      shapes.push({ index, points: size === 4 ? standClear(shown) : shown });
    }
  }
  return shapes;
}
