// Draws where the scanner measured each code, over the displayed image.
//
// The report counts pixels in the stored image. A browser turns a phone photo the way its EXIF tag
// says before it shows it, so each point is turned the same way first.

const SVG = 'http://www.w3.org/2000/svg';

// The EXIF orientation of a JPEG, 1 to 8. 1, as stored, for every other file.
export function orientationOf(buffer) {
  const view = new DataView(buffer);
  if (view.byteLength < 4 || view.getUint16(0) !== 0xffd8) return 1;
  let at = 2;
  while (at + 4 <= view.byteLength) {
    const marker = view.getUint16(at);
    if (marker < 0xff01 || marker === 0xffda) return 1;
    const size = view.getUint16(at + 2);
    if (marker === 0xffe1 && at + 18 <= view.byteLength && view.getUint32(at + 4) === 0x45786966) {
      const tiff = at + 10;
      const little = view.getUint16(tiff) === 0x4949;
      const entries = tiff + view.getUint32(tiff + 4, little);
      if (entries + 2 > view.byteLength) return 1;
      const count = view.getUint16(entries, little);
      for (let index = 0; index < count; index += 1) {
        const entry = entries + 2 + index * 12;
        if (entry + 10 > view.byteLength) return 1;
        if (view.getUint16(entry, little) === 0x0112) {
          const value = view.getUint16(entry + 8, little);
          return value >= 1 && value <= 8 ? value : 1;
        }
      }
      return 1;
    }
    at += 2 + size;
  }
  return 1;
}

// A point of the stored image, in the displayed one. width and height are the displayed size.
export function turned({ x, y }, orientation, width, height) {
  switch (orientation) {
    case 2: return [width - x, y];
    case 3: return [width - x, height - y];
    case 4: return [x, height - y];
    case 5: return [y, x];
    case 6: return [width - y, x];
    case 7: return [width - y, height - x];
    case 8: return [y, height - x];
    default: return [x, y];
  }
}

export function clearOutlines(svg) {
  svg.replaceChildren();
}

export function drawOutlines(svg, image, detections, orientation) {
  const { naturalWidth: width, naturalHeight: height } = image;
  clearOutlines(svg);
  if (!width || !height) return;
  svg.setAttribute('viewBox', `0 0 ${width} ${height}`);
  for (const detection of detections) {
    for (const { geometry } of detection.occurrences ?? []) {
      if (geometry.kind !== 'quad' && geometry.kind !== 'segment') continue;
      const shape = document.createElementNS(SVG, geometry.kind === 'quad' ? 'polygon' : 'polyline');
      shape.setAttribute('points', geometry.points
        .map((point) => turned(point, orientation, width, height).join(',')).join(' '));
      svg.append(shape);
    }
  }
}
