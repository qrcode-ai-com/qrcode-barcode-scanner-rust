// SPDX-License-Identifier: MIT
// Plain functions that turn a scan report into what the panel shows. No DOM and no Canva API, so
// the unit tests run them in Node. Adapted from integrations/browser-extension/src/results.js.
// Decoded text comes from the image, which anyone can make: it is only ever shown as text.

export const PROFILES = ['fast', 'frame', 'full'];
export const DEFAULT_PROFILE = 'full';

const SYMBOLOGY_NAMES = {
  qr_code: 'QR Code',
  micro_qr_code: 'Micro QR Code',
  rectangular_micro_qr_code: 'rMQR Code',
  data_matrix: 'Data Matrix',
  aztec: 'Aztec',
  pdf417: 'PDF417',
  maxi_code: 'MaxiCode',
  ean13: 'EAN-13',
  ean8: 'EAN-8',
  upc_a: 'UPC-A',
  upc_e: 'UPC-E',
  code128: 'Code 128',
  code39: 'Code 39',
  code93: 'Code 93',
  codabar: 'Codabar',
  itf: 'ITF',
  data_bar: 'GS1 DataBar',
  data_bar_limited: 'GS1 DataBar Limited',
  data_bar_expanded: 'GS1 DataBar Expanded',
  telepen: 'Telepen',
};

/** The name of a symbology, a proper name in every language; a newer wire value as it is. */
export function symbologyName(symbology) {
  return Object.hasOwn(SYMBOLOGY_NAMES, symbology) ? SYMBOLOGY_NAMES[symbology] : String(symbology);
}

// The payload kinds the panel names; any other kind is shown as plain text.
export const PAYLOAD_KINDS = ['url', 'wifi', 'email', 'sms', 'tel', 'geo', 'gs1',
  'gs1_digital_link', 'me_card', 'crypto', 'v_card', 'v_event', 'text'];

export function payloadKind(payload) {
  const kind = payload && typeof payload.kind === 'string' ? payload.kind : 'text';
  return PAYLOAD_KINDS.includes(kind) ? kind : 'text';
}

// Characters that change how text looks without being visible themselves: C0 and C1 controls
// (tab and line breaks stay), direction overrides and isolates, and zero-width characters.
const HIDDEN = new RegExp(['[\\u0000-\\u0008\\u000B\\u000C\\u000E-\\u001F\\u007F-\\u009F',
  '\\u061C\\u200B-\\u200F\\u202A-\\u202E\\u2060-\\u2069\\uFEFF]'].join(''), 'gu');

/** The decoded text with each hidden character shown as a visible <U+XXXX> marker. */
export function visibleText(text) {
  const value = String(text);
  let hidden = 0;
  const shown = value.replace(HIDDEN, (character) => {
    hidden += 1;
    return `⟨U+${character.codePointAt(0).toString(16).toUpperCase().padStart(4, '0')}⟩`;
  });
  return { shown, hidden };
}

/**
 * One row per detection, in report order. `matches` is true when an expected text was typed
 * and the decoded text equals it exactly, false when one was typed and differs, null otherwise.
 */
export function describeDetections(report, expected = '') {
  const detections = report && Array.isArray(report.detections) ? report.detections : [];
  const wanted = String(expected);
  return detections.map((detection, index) => {
    const content = detection.content ?? {};
    const text = typeof content.text === 'string' ? content.text : '';
    const { shown, hidden } = visibleText(text);
    return {
      index,
      symbology: detection.symbology,
      format: symbologyName(detection.symbology),
      kind: payloadKind(detection.payload),
      text,
      shown,
      hidden,
      lossy: content.charset === 'unknown',
      matches: wanted === '' ? null : text === wanted,
    };
  });
}

// What the code itself says. Its numbers, such as the position in a geo: code, stay exact.
const DECODED = new Set(['content', 'payload']);

/**
 * The report as the panel prints it: JSON whose measurements (times, coordinates and ratios) have
 * one decimal at most, the rounding Canva asks for. Decoded values are left as they are.
 */
export function reportText(report) {
  const round = (value, key) => {
    if (DECODED.has(key)) return value;
    if (typeof value === 'number') return Math.round(value * 10) / 10;
    if (Array.isArray(value)) return value.map((item) => round(item));
    if (value === null || typeof value !== 'object') return value;
    return Object.fromEntries(Object.entries(value).map(([name, item]) => [name, round(item, name)]));
  };
  return JSON.stringify(round(report), null, 2);
}

/** True when a code of the report holds a web address. */
export function hasLink(report) {
  return (report?.detections ?? []).some(({ payload }) => ['url', 'gs1_digital_link'].includes(payload?.kind));
}

/** True when the time budget ended the scan, so codes may be missing from the report. */
export function ranOutOfTime(report) {
  return report?.trace?.budget_exhausted === true;
}

/** The state a finished scan of one image ends in: result, empty or inconclusive. */
export function finalState(report) {
  const found = report && Array.isArray(report.detections) ? report.detections.length : 0;
  if (found > 0) return 'result';
  return ranOutOfTime(report) ? 'inconclusive' : 'empty';
}

/**
 * A file size as a person reads it: whole kilobytes under 1 MB, then megabytes with one decimal at
 * most. The units are the names Intl.NumberFormat takes.
 */
export function fileSize(bytes) {
  const kilobytes = Math.ceil(bytes / 1024);
  return kilobytes < 1024 ? { unit: 'kilobyte', value: kilobytes }
    : { unit: 'megabyte', value: Math.round(bytes / 1024 / 1024 * 10) / 10 };
}

/** How far a scan is, in percent: an image counts for a half once its file is here. */
export function progressValue({ image, total, step }) {
  const done = { start: 0.1, download: 0.2, read: 0.5 }[step];
  return Math.round((image - 1 + done) / total * 100);
}

/** The state of a scan of several images: the best of their states, error when all failed. */
export function combinedState(items) {
  const states = items.map((item) => (item.report ? finalState(item.report) : 'error'));
  for (const state of ['result', 'inconclusive', 'empty']) if (states.includes(state)) return state;
  return 'error';
}

export function chooseProfile(stored) {
  return PROFILES.includes(stored) ? stored : DEFAULT_PROFILE;
}
