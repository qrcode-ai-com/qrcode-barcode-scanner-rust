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

const sizes = new WeakMap(); // layer -> what keeps its line widths

function node(tag, attributes) {
  const made = document.createElementNS(SVG, tag);
  for (const [name, value] of Object.entries(attributes)) made.setAttribute(name, value);
  return made;
}

export function clearOutlines(svg, tags) {
  sizes.get(svg)?.disconnect();
  svg.replaceChildren();
  tags.replaceChildren();
}

// The frame around the bars of a barcode, as four points of the displayed image, or null.
//
// For a barcode the report gives one line, where the scanner read across the bars, and not how high
// they are. The picture says the rest: this walks away from the line on both sides for as long as
// the same bars are still there, once near each end because a label is seldom level, and past both
// ends for as long as a bar comes before the empty margin.
function frameOfBars(image, [start, end], width, height) {
  const length = Math.hypot(end[0] - start[0], end[1] - start[1]);
  if (length < 24) return null;
  const along = [(end[0] - start[0]) / length, (end[1] - start[1]) / length];
  const across = [-along[1], along[0]];
  const point = (at, away) => [0, 1].map((axis) => start[axis] + along[axis] * at + across[axis] * away);
  const spare = length * 0.15; // how far past an end a bar may be
  const beyond = length * 0.35; // and how far the empty margin after it is looked for
  const reach = length * 1.2; // how far from the line the bars may go

  // The part of the image around the line, as light and dark.
  const around = [-beyond, length + beyond].flatMap((at) => [-reach, reach].map((away) => point(at, away)));
  const [left, right] = [Math.min, Math.max].map((pick) => pick(...around.map(([x]) => x)));
  const [top, bottom] = [Math.min, Math.max].map((pick) => pick(...around.map(([, y]) => y)));
  const box = [Math.max(0, Math.floor(left)), Math.max(0, Math.floor(top)),
    Math.min(width, Math.ceil(right)), Math.min(height, Math.ceil(bottom))];
  const scale = Math.min(1, 900 / length);
  const canvas = document.createElement('canvas');
  canvas.width = Math.max(1, Math.round((box[2] - box[0]) * scale));
  canvas.height = Math.max(1, Math.round((box[3] - box[1]) * scale));
  const context = canvas.getContext('2d', { willReadFrequently: true });
  let data;
  try {
    context.drawImage(image, box[0], box[1], box[2] - box[0], box[3] - box[1], 0, 0, canvas.width, canvas.height);
    ({ data } = context.getImageData(0, 0, canvas.width, canvas.height));
  } catch {
    return null; // a picture the page may show and not read
  }
  const light = ([x, y]) => {
    const [column, row] = [Math.floor((x - box[0]) * scale), Math.floor((y - box[1]) * scale)];
    if (column < 0 || row < 0 || column >= canvas.width || row >= canvas.height) return NaN;
    const at = (row * canvas.width + column) * 4;
    return 0.299 * data[at] + 0.587 * data[at + 1] + 0.114 * data[at + 2];
  };

  const count = Math.max(24, Math.round(length * scale));
  const step = length / count;
  const line = Float64Array.from({ length: count }, (_, index) => light(point((index + 0.5) * step, 0)));
  // How alike the bars of the line and those at this distance are, moved by shift, over the samples
  // first to last: 1 for the same bars, about 0 for anything else.
  const likeness = (away, shift, first, last) => {
    let [n, x, y, xx, yy, xy] = [0, 0, 0, 0, 0, 0];
    for (let index = first; index < last; index += 1) {
      const [one, other] = [line[index], light(point((index + 0.5 + shift) * step, away))];
      if (Number.isNaN(one) || Number.isNaN(other)) continue;
      n += 1; x += one; y += other; xx += one * one; yy += other * other; xy += one * other;
    }
    if (n < (last - first) * 0.9) return 0;
    const spread = Math.sqrt((n * xx - x * x) * (n * yy - y * y));
    return spread > 0 ? (n * xy - x * y) / spread : 0;
  };
  const stride = Math.max(1 / scale, length / 300);
  // How far the bars go on one side, and how much they lean on the way.
  const walk = (side, first, last) => {
    let [reached, moved, missed] = [0, 0, 0];
    for (let away = stride; away <= reach && missed <= 3; away += stride) {
      const [best, shift] = [-2, -1, 0, 1, 2]
        .map((move) => [likeness(side * away, moved + move, first, last), moved + move])
        .reduce((one, other) => (other[0] > one[0] ? other : one));
      if (best > 0.7) [reached, moved, missed] = [away, shift, 0];
      else missed += 1;
    }
    return { away: side * reached, lean: reached === 0 ? 0 : (moved * step) / (side * reached) };
  };
  const part = Math.round(count * 0.3);
  const [first, last] = [[0, part], [count - part, count]].map((ends) => [walk(-1, ...ends), walk(1, ...ends)]);
  if ([first, last].some(([above, below]) => below.away - above.away < length * 0.04)) return null;

  // Past each end: the margin starts where no bar comes for six times the thinnest one. Inside a
  // barcode no gap is wider than four.
  const middle = (Math.min(...line) + Math.max(...line)) / 2;
  const runs = [];
  line.forEach((value, index) => {
    if (index > 0 && (value < middle) === (line[index - 1] < middle)) runs[runs.length - 1] += 1;
    else runs.push(1);
  });
  const thin = [...runs].sort((one, other) => one - other)[Math.floor(runs.length / 5)];
  const past = (from, side) => {
    let last = 0;
    for (let out = 1; out * step <= beyond; out += 1) {
      if (light(point(from + side * out * step, 0)) < middle) {
        if (out * step > spare) return 0;
        last = out;
      } else if (out - last > 6 * thin) {
        return last * step;
      }
    }
    return 0; // no margin was met: the line alone is known
  };
  const margin = Math.max(length * 0.008, 1);
  // Both edges are straight: they pass through what was measured near each end.
  const corner = (at, side, { lean }) => {
    const share = (at / length - 0.15) / 0.7;
    const away = first[side].away + (last[side].away - first[side].away) * share + (side === 0 ? -margin : margin);
    return point(at + lean * away, away);
  };
  const from = -past(0, -1) - margin;
  const to = length + past(length, 1) + margin;
  return [corner(from, 0, first[0]), corner(to, 0, last[0]), corner(to, 1, last[1]), corner(from, 1, first[1])];
}

// Each place the scanner measured: four corners for a 2D code. For a barcode, the frame around the
// bars it crossed, or the line alone when the picture does not show where they end.
// A code without a measured place has a card and no outline. tags is the layer of the numbers, one
// button per place, shown when there are several codes, and nameOf(code) is what a screen reader says
// of it.
export function drawOutlines(svg, tags, image, detections, orientation, isMatrix, nameOf) {
  const { naturalWidth: width, naturalHeight: height } = image;
  clearOutlines(svg, tags);
  if (!width || !height) return;
  svg.setAttribute('viewBox', `0 0 ${width} ${height}`);
  // One pixel of the page, in pixels of the image: the lines keep their width at every size.
  const measure = () => svg.style.setProperty('--px', String(width / (svg.getBoundingClientRect().width || width)));
  const observer = new ResizeObserver(measure);
  observer.observe(svg);
  sizes.set(svg, observer);
  measure();

  const prism = node('linearGradient', { id: 'prism', x1: 0, y1: 1, x2: 1, y2: 0 });
  for (const [offset, name] of [[0, 'violet'], [0.5, 'blue'], [1, 'turquoise']]) {
    prism.append(node('stop', { offset, class: name }));
  }
  svg.append(prism);

  detections.forEach((detection, index) => {
    for (const occurrence of Array.isArray(detection.occurrences) ? detection.occurrences : []) {
      const geometry = occurrence?.geometry ?? {};
      const points = (Array.isArray(geometry.points) ? geometry.points : [])
        .filter((point) => Number.isFinite(point?.x) && Number.isFinite(point?.y))
        .map((point) => turned(point, orientation, width, height));
      const kind = isMatrix(detection) ? 'matrix' : 'linear';
      let quad = geometry.kind === 'quad' && points.length === 4;
      const dots = geometry.kind === 'partial' && points.length > 0; // points that form no known shape
      if (!quad && !dots && !(geometry.kind === 'segment' && points.length === 2)) continue;
      const frame = !quad && !dots && kind === 'linear' ? frameOfBars(image, points, width, height) : null;
      if (frame !== null) {
        points.splice(0, 2, ...frame);
        quad = true;
      }
      if (quad) points.splice(0, 4, ...standClear(points, kind, width));
      const code = String(index + 1);
      const group = node('g', { class: quad ? kind : `${kind} ${dots ? 'dots' : 'line'}`, 'data-code': code });
      group.style.setProperty('--turn', String(Math.min(index, 7)));
      const line = { points: points.map((point) => point.join(',')).join(' '), pathLength: 1 };
      for (const part of dots ? [] : ['halo', 'edge']) {
        group.append(node(quad ? 'polygon' : 'polyline', { class: part, ...line }));
      }
      if (!quad) { // a line of no length with round ends is a dot
        const at = points.map(([x, y]) => `M${x} ${y}h0.01`).join('');
        if (dots) group.append(node('path', { class: 'ends halo', d: at }));
        group.append(node('path', { class: 'ends', d: at }));
      }
      svg.append(group);
      if (detections.length > 1) tags.append(numberTag(code, nameOf(code), kind, points, width, height));
    }
  });
}

// The frame of a code, moved outward. A reader needs the empty margin around a code: a line drawn on
// its edge would stop a phone from scanning the picture on the screen. A barcode needs that margin at
// its two ends, and its first two points are the two ends of one side.
function standClear(points, kind, width) {
  const side = (from, to) => Math.hypot(points[to][0] - points[from][0], points[to][1] - points[from][1]);
  const thin = width * 0.004;
  const [along, across] = kind === 'linear' ? [side(0, 1) * 0.07 + thin, thin]
    : Array(2).fill(Math.min(side(0, 1), side(1, 2)) * 0.07 + thin);
  return points.map((point, index) => {
    const moved = [...point];
    for (const [other, by] of [[index ^ 1, along], [3 - index, across]]) {
      const length = side(other, index) || 1;
      for (const axis of [0, 1]) moved[axis] += (point[axis] - points[other][axis]) / length * by;
    }
    return moved;
  });
}

// The number of a code, clear of the code itself: past its highest left corner, seen from its
// middle, and never outside the image.
function numberTag(code, name, kind, points, width, height) {
  const middle = [0, 1].map((axis) => points.reduce((sum, point) => sum + point[axis], 0) / points.length);
  const corner = [...points].sort((one, other) => (one[0] + one[1]) - (other[0] + other[1]))[0];
  const length = Math.hypot(corner[0] - middle[0], corner[1] - middle[1]) || 1;
  const tag = document.createElement('button');
  tag.type = 'button';
  tag.className = `tag ${kind}`;
  tag.dataset.code = code;
  tag.textContent = code;
  tag.setAttribute('aria-label', name);
  ['left', 'top'].forEach((side, axis) => {
    const at = corner[axis] / (axis === 0 ? width : height) * 100;
    const away = (corner[axis] - middle[axis]) / length * 1.3;
    tag.style[side] = `clamp(1rem, calc(${at.toFixed(3)}% + ${away.toFixed(3)}rem), calc(100% - 1rem))`;
  });
  return tag;
}
