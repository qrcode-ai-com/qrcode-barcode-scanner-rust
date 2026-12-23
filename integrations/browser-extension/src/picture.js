// Plain functions that place the codes of a report on the picture that was read. No DOM and no
// browser API, so the unit tests run them in Node.
//
// The engine measures a file's pixels as they are stored. A browser shows a JPEG the way its EXIF
// orientation says, which is how most phones mark a photo taken upright: the points are turned
// the same way before they are drawn.

/** The EXIF orientation of a JPEG, 1 to 8; 1 for every other file and for a broken one. */
export function jpegOrientation(bytes) {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  try {
    if (view.getUint16(0) !== 0xFFD8) return 1;
    for (let at = 2; view.getUint8(at) === 0xFF; at += 2 + view.getUint16(at + 2)) {
      const marker = view.getUint8(at + 1);
      if (marker === 0xDA) return 1;
      if (marker !== 0xE1 || view.getUint32(at + 4) !== 0x45786966) continue; // "Exif"
      const tiff = at + 10;
      const little = view.getUint16(tiff) === 0x4949;
      const list = tiff + view.getUint32(tiff + 4, little);
      for (let entry = 0; entry < view.getUint16(list, little); entry += 1) {
        const field = list + 2 + entry * 12;
        if (view.getUint16(field, little) !== 0x0112) continue;
        const value = view.getUint16(field + 8, little);
        return value >= 1 && value <= 8 ? value : 1;
      }
      return 1;
    }
  } catch { /* the file ends early */ }
  return 1;
}

/** A stored pixel's place on the picture as shown, which is `width` by `height`. */
export function asShown({ x, y }, orientation, width, height) {
  switch (orientation) {
    case 2: return { x: width - x, y };
    case 3: return { x: width - x, y: height - y };
    case 4: return { x, y: height - y };
    case 5: return { x: y, y: x };
    case 6: return { x: width - y, y: x };
    case 7: return { x: width - y, y: height - x };
    case 8: return { x: y, y: height - x };
    default: return { x, y };
  }
}

/**
 * The shapes to draw: one per place a code was seen, in stored pixels, with the row of the code.
 * Four points are the corners of a code. Two are the line along which a barcode was read: the
 * report does not say how tall its bars are, so nothing more is drawn.
 */
export function shapes(report) {
  const detections = report && Array.isArray(report.detections) ? report.detections : [];
  return detections.flatMap((detection, index) => {
    const seen = Array.isArray(detection.occurrences) ? detection.occurrences : [];
    return seen.map((one) => one?.geometry?.points)
      .filter((points) => Array.isArray(points) && (points.length === 2 || points.length === 4)
        && points.every((point) => Number.isFinite(point?.x) && Number.isFinite(point?.y)))
      .map((points) => ({ index, points: points.map(({ x, y }) => ({ x, y })) }));
  });
}

/** An SVG path through the points, a little outside a code so that its edge stays visible. */
export function outline(points) {
  const closed = points.length > 2;
  const middle = { x: 0, y: 0 };
  for (const { x, y } of points) {
    middle.x += x / points.length;
    middle.y += y / points.length;
  }
  const grow = closed ? 1.08 : 1;
  const path = points.map(({ x, y }) => [middle.x + (x - middle.x) * grow,
    middle.y + (y - middle.y) * grow].map((value) => value.toFixed(1)).join(' '));
  return `M${path.join('L')}${closed ? 'Z' : ''}`;
}
