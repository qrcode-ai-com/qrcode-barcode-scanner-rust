// SPDX-License-Identifier: MIT
// The few elements the panel builds by hand. Text always goes in as text, never as markup.

export function element(tag, attributes = {}, ...children) {
  const node = document.createElement(tag);
  for (const [name, value] of Object.entries(attributes)) node.setAttribute(name, value);
  node.append(...children);
  return node;
}

// Drawn inline, so that an icon follows the text colour in every theme.
const ICONS = {
  close: 'M5 5l10 10M15 5L5 15',
  info: 'M10 9v5M10 6v.5M10 2.5a7.5 7.5 0 1 0 0 15a7.5 7.5 0 0 0 0-15',
  alert: 'M10 8v4M10 14v.5M10 3L2.5 16.5h15L10 3',
  external: 'M8 4H4v12h12v-4M11 4h5v5M16 4l-7 7',
};

export function icon(name) {
  const SVG = 'http://www.w3.org/2000/svg';
  const svg = document.createElementNS(SVG, 'svg');
  svg.setAttribute('viewBox', '0 0 20 20');
  svg.setAttribute('class', `icon icon-${name}`);
  svg.setAttribute('aria-hidden', 'true');
  const path = document.createElementNS(SVG, 'path');
  path.setAttribute('d', ICONS[name]);
  svg.append(path);
  return svg;
}

/**
 * A link that opens in a new browser tab, only when it is clicked. The page it opens cannot reach
 * the panel (noopener) and is not told where the click came from (noreferrer).
 */
export function externalLink(href, text, attributes = {}) {
  return element('a', { href, target: '_blank', rel: 'noopener noreferrer', draggable: 'false', ...attributes }, text, icon('external'));
}

/**
 * A decoded text, as a link when it is a web address. The address stays whole, and the tooltip gives
 * the one the browser opens. A host that the text writes otherwise is named under it, in ASCII.
 */
export function decodedText({ link, shown, host }, newTab) {
  const text = element('p', { class: 'text', dir: 'auto' }, link ? externalLink(link, shown, { title: `${newTab}: ${link}` }) : shown);
  return host ? [text, element('p', { class: 'help' }, `${newTab}: `, element('bdi', { dir: 'ltr' }, host))] : [text];
}

/**
 * A message with its close button. `lines` are its sentences, the first one being the message.
 * `onClose` gets the box, and whether a pointer closed it: a key press is a click of detail 0.
 */
export function noticeBox({ key, tone = 'info', lines, detail = '', closeLabel, onClose }) {
  const [message, ...advice] = lines;
  const text = element('div', { class: 'notice-text' }, element('p', { class: 'notice-message' }, message));
  for (const line of advice) text.append(element('p', {}, line));
  if (detail) text.append(element('p', { class: 'help', dir: 'auto' }, detail));
  const close = element('button', { type: 'button', class: 'icon-button notice-close', 'aria-label': closeLabel, title: closeLabel }, icon('close'));
  const box = element('div', { class: `notice ${tone}`, 'data-notice': key }, icon(tone === 'info' ? 'info' : 'alert'), text, close);
  close.addEventListener('click', (event) => onClose(box, event.detail > 0));
  return box;
}
