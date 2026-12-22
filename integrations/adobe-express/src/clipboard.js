// SPDX-License-Identifier: MIT
// What may leave the panel through the clipboard or a drag: a value whose Copy button was pressed,
// and what the user typed in the text field. The panel's own words and pictures cannot be
// selected, copied or dragged onto the page being designed.

const editable = (target) => target instanceof Element && target.closest('input[type="text"], textarea') !== null;

export function guardInterface(root = document) {
  for (const type of ['copy', 'cut', 'selectstart', 'contextmenu']) {
    root.addEventListener(type, (event) => {
      const target = event.target instanceof Element ? event.target : event.target?.parentElement;
      if (!editable(target)) event.preventDefault();
    });
  }
  root.addEventListener('dragstart', (event) => event.preventDefault());
  // A file dropped here would replace the panel with that file.
  for (const type of ['dragover', 'drop']) root.addEventListener(type, (event) => event.preventDefault());
}

/** For a browser that refuses the clipboard API to an embedded panel. */
function copySelection(text) {
  const active = document.activeElement;
  const field = document.createElement('textarea');
  field.value = text;
  field.readOnly = true;
  field.className = 'visually-hidden';
  document.body.append(field);
  field.select();
  let copied = false;
  try {
    copied = document.execCommand('copy');
  } catch {
    copied = false;
  }
  field.remove();
  active?.focus?.({ preventScroll: true });
  return copied;
}

/** Copy a value exactly as it was read. True when it is on the clipboard. */
export async function copyText(text) {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    return copySelection(text);
  }
}
