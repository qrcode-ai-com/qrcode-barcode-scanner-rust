// The look the scanner takes from the page: the colours and the corner radius of the theme's or
// the template's own primary button, as the browser computes them. Contrast is measured, never
// assumed: a text the visitor could not read well makes the scanner use its own colours. Used on
// the page and in the block editor.

// The colours of QR Code AI, for a light page and for a dark one: accent and the text on it.
const OWN = {
  light: [[0x6A, 0x4F, 0xD8], [0xFF, 0xFF, 0xFF]],
  dark: [[0xA9, 0x8B, 0xFF], [0x07, 0x0A, 0x16]],
};
// The primary button of WordPress themes, then the one of Bootstrap, which Joomla templates use.
const BUTTONS = ['wp-block-button__link wp-element-button', 'btn btn-primary'];
// WordPress gives this grey to every theme that chooses no button colour: nobody's choice.
const WORDPRESS_DEFAULT = '50,55,60';
// scanner.css gives the measured button this radius under every rule of the page: seen again, the
// page has none of its own.
const NO_RADIUS = '7.25px';
// WCAG 2.2: 4.5 for text (1.4.3). Below 1.2 a filled button melts into the page.
const TEXT_CONTRAST = 4.5;
const FILL_CONTRAST = 1.2;

/** [red, green, blue, alpha] of a computed colour, or null when it is not in the rgb() form. */
export function parseColour(value) {
  const match = /^rgba?\(\s*([\d.]+)[\s,]+([\d.]+)[\s,]+([\d.]+)(?:[\s,/]+([\d.]+)(%?))?\s*\)$/.exec(value);
  if (!match) return null;
  const alpha = match[4] === undefined ? 1 : Number(match[4]) / (match[5] ? 100 : 1);
  return [...match.slice(1, 4).map(Number), alpha];
}

function luminance(colour) {
  const [red, green, blue] = colour.map((value) => {
    const part = value / 255;
    return part <= 0.04045 ? part / 12.92 : ((part + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
}

/** The WCAG contrast ratio of two opaque colours, 1 to 21. */
export function contrast(first, second) {
  const [low, high] = [luminance(first), luminance(second)].sort((a, b) => a - b);
  return (high + 0.05) / (low + 0.05);
}

/** `share` of `over` on `under`. */
export function mix(over, under, share) {
  return [0, 1, 2].map((index) => Math.round(over[index] * share + under[index] * (1 - share)));
}

const css = (colour) => `rgb(${colour.slice(0, 3).join(' ')})`;

/**
 * The look for a page, from what was measured on it: `text` and `surface`, the page's own text and
 * background, and `buttons`, the primary buttons found, as { fill, ink, radius }. Colours are
 * [r, g, b, alpha] or null. `from` says whose colours they are: the page's or our own.
 */
export function chooseLook({ text, surface, buttons }) {
  const dark = contrast(text, [0, 0, 0]) > contrast(text, [255, 255, 255]);
  // Behind a picture the measured background can be the wrong one: the text tells.
  const behind = surface && contrast(text, surface) >= 3 ? surface : dark ? [0, 0, 0] : [255, 255, 255];
  const usable = buttons.find(({ fill, ink }) => fill && ink && fill[3] === 1 && ink[3] === 1
    && fill.slice(0, 3).join() !== WORDPRESS_DEFAULT
    && contrast(ink, fill) >= TEXT_CONTRAST && contrast(fill, behind) >= FILL_CONTRAST);
  const [fill, ink] = usable ? [usable.fill, usable.ink] : OWN[dark ? 'dark' : 'light'];
  const radius = buttons.map((button) => button.radius).find((value) => value && value !== NO_RADIUS);
  const away = contrast(ink, [0, 0, 0]) > contrast(ink, [255, 255, 255]) ? [0, 0, 0] : [255, 255, 255];
  const muted = [0.72, 0.84].map((share) => mix(text, behind, share))
    .find((colour) => contrast(colour, behind) >= TEXT_CONTRAST);
  return {
    from: usable ? 'page' : 'own',
    scheme: dark ? 'dark' : 'light',
    text: css(text),
    accent: css(fill),
    ink: css(ink),
    hover: css(mix(fill, away, 0.86)),
    muted: muted ? css(muted) : 'inherit',
    // A share of the button's size is a pill or a circle.
    radius: radius ? (radius.endsWith('%') && radius !== '0%' ? '999px' : radius) : null,
  };
}

function measure(root) {
  const page = root.ownerDocument.defaultView;
  const buttons = [];
  for (const names of BUTTONS) {
    const probe = root.ownerDocument.createElement('span');
    probe.className = `qrbs__probe ${names}`;
    probe.setAttribute('aria-hidden', 'true');
    root.append(probe);
    const style = page.getComputedStyle(probe);
    buttons.push({
      // A gradient has no single colour to measure.
      fill: style.backgroundImage === 'none' ? parseColour(style.backgroundColor) : null,
      ink: parseColour(style.color),
      radius: style.borderTopLeftRadius.split(' ')[0],
    });
    probe.remove();
  }
  let surface = null;
  for (let element = root; element && !surface; element = element.parentElement) {
    const colour = parseColour(page.getComputedStyle(element).backgroundColor);
    if (colour && colour[3] === 1) surface = colour;
  }
  return { text: parseColour(page.getComputedStyle(root).color) ?? [0, 0, 0, 1], surface, buttons };
}

/** Gives `root` the look of its page. */
export function applyLook(root) {
  const look = chooseLook(measure(root));
  root.dataset.qrbsColours = look.from;
  root.dataset.qrbsScheme = look.scheme;
  for (const name of ['text', 'accent', 'ink', 'hover', 'muted', 'radius']) {
    if (look[name]) root.style.setProperty(`--qrbs-${name}`, look[name]);
    else root.style.removeProperty(`--qrbs-${name}`);
  }
  return look;
}

/** Applies the look now and each time the page changes its own; returns the function that stops. */
export function followLook(root) {
  const { defaultView: page, documentElement, body } = root.ownerDocument;
  let frame = 0;
  const again = () => {
    page.cancelAnimationFrame(frame);
    frame = page.requestAnimationFrame(() => applyLook(root));
  };
  applyLook(root);
  // Late stylesheets, the system's light or dark setting, and a theme switch in the page.
  page.addEventListener('load', again);
  const scheme = page.matchMedia('(prefers-color-scheme: dark)');
  scheme.addEventListener('change', again);
  const observer = new page.MutationObserver(again);
  for (const element of [documentElement, body]) {
    if (element) observer.observe(element, { attributes: true });
  }
  return () => {
    page.cancelAnimationFrame(frame);
    page.removeEventListener('load', again);
    scheme.removeEventListener('change', again);
    observer.disconnect();
  };
}
