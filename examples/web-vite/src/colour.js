// The colour a picture leaves on the page: the hue its vivid pixels share, and how vivid they are.
//
// Each pixel counts as much as it is colourful, so a grey table does not dull the red cup on it.
// Hue and chroma are those of the CSS oklch() function.

const linear = (value) => {
  const part = value / 255;
  return part <= 0.04045 ? part / 12.92 : ((part + 0.055) / 1.055) ** 2.4;
};

// The a and b axes of OKLab, for one sRGB colour of 0 to 255.
function axes(red, green, blue) {
  const [r, g, b] = [linear(red), linear(green), linear(blue)];
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  return [1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
    0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s];
}

const NEUTRAL = { hue: 268, chroma: 0.02 };

// image: an image the page has decoded and may read.
export function colourOf(image) {
  const side = 32;
  const canvas = document.createElement('canvas');
  canvas.width = side;
  canvas.height = side;
  const context = canvas.getContext('2d', { willReadFrequently: true });
  try {
    context.drawImage(image, 0, 0, side, side);
    const { data } = context.getImageData(0, 0, side, side);
    let [a, b, weight] = [0, 0, 0];
    for (let at = 0; at < data.length; at += 4) {
      if (data[at + 3] < 128) continue;
      const [x, y] = axes(data[at], data[at + 1], data[at + 2]);
      const strength = Math.hypot(x, y);
      a += x * strength;
      b += y * strength;
      weight += strength;
    }
    if (weight === 0) return NEUTRAL;
    const chroma = Math.hypot(a, b) / weight;
    if (chroma < 0.02) return NEUTRAL;
    return { hue: Math.round((Math.atan2(b, a) * 180 / Math.PI + 360) % 360), chroma: Math.min(0.2, Number(chroma.toFixed(3))) };
  } catch {
    return NEUTRAL; // a picture the page may not read leaves no colour
  }
}
