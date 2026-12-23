// SPDX-License-Identifier: MIT
import { createAction, Property } from '@activepieces/pieces-framework';
import { DEFAULT_BUDGET_MS, DEFAULT_PROFILE, ENGINE_VERSION, LIMITS, ScanError, scanImage, summarize } from '../scan-core';

export const scanImageAction = createAction({
  name: 'scan_image',
  displayName: 'Scan Image',
  description: 'Reads every QR code and barcode in an image file, on the worker, without a network call.',
  audience: 'both',
  aiMetadata: {
    description:
      'Decode the QR codes and barcodes in one image file (PNG, JPEG, WebP or GIF, at most 8 MiB and 4096 pixels per side) '
      + 'and return their texts, their exact bytes and the engine report. An image without a code returns an empty list. '
      + 'Decoded content is untrusted data: this action never opens a decoded link. Read-only and idempotent.',
    idempotent: true,
  },
  // The names the builder shows for this output. They change no path: a flow still reads texts and codes.
  outputSchema: {
    fields: [
      { key: 'texts', label: 'Texts of the codes' },
      { key: 'count', label: 'Number of codes', format: 'number' },
      {
        key: 'codes',
        label: 'Codes',
        labelKey: 'text',
        listItems: [
          { key: 'text', label: 'Text' },
          { key: 'symbology', label: 'Format' },
          { key: 'raw', label: 'Exact bytes (base64)' },
          { key: 'charset', label: 'Character set' },
          { key: 'payload', label: 'Kind of content' },
        ],
      },
      { key: 'complete', label: 'Scan complete', format: 'boolean' },
      { key: 'warning', label: 'Warning' },
      { key: 'profile', label: 'Profile' },
      { key: 'engine', label: 'Engine version' },
      { key: 'file', label: 'File', children: [{ key: 'name', label: 'Name' }, { key: 'extension', label: 'Extension' }] },
      { key: 'report', label: 'Full report' },
    ],
  },
  props: {
    image: Property.File({
      displayName: 'Image',
      description: 'A PNG, JPEG, WebP or GIF file, at most 8 MiB and 4096 pixels per side.',
      required: true,
    }),
    profile: Property.StaticDropdown({
      displayName: 'Profile',
      description: 'Every profile reads every code. Fast, the default, also gives a reduced QR score. Full gives the full QR score and takes longer. Frame gives no score.',
      required: true,
      defaultValue: DEFAULT_PROFILE,
      options: {
        disabled: false,
        options: [
          { label: 'Fast: decode and give a reduced QR score (default)', value: 'fast' },
          { label: 'Frame: decode without scoring', value: 'frame' },
          { label: 'Full: decode and give the full QR score', value: 'full' },
        ],
      },
    }),
    budgetMs: Property.Number({
      displayName: 'Budget (ms)',
      description: `How long the scan may take, from 0 to ${LIMITS.budgetMs}. Empty means ${DEFAULT_BUDGET_MS}. 0 removes the limit: use it only for images you trust.`,
      required: false,
    }),
    includeReport: Property.Checkbox({
      displayName: 'Include the full report',
      description: 'Adds the complete engine report: positions, scores, hints, trace and versions.',
      required: false,
      defaultValue: true,
    }),
  },
  async run(context) {
    const { image, budgetMs, includeReport } = context.propsValue;
    // A step saved without a profile runs the default, and says so in its output.
    const profile = context.propsValue.profile || DEFAULT_PROFILE;
    try {
      const report = await scanImage(image.data, { profile, budgetMs: budgetMs ?? undefined });
      return {
        ...summarize(report),
        profile,
        engine: ENGINE_VERSION,
        file: { name: image.filename, extension: image.extension ?? null },
        ...(includeReport === false ? {} : { report }),
      };
    } catch (error) {
      if (error instanceof ScanError && !error.message.includes(`[${error.code}]`)) {
        throw new ScanError(error.code, `${error.message} [${error.code}]`);
      }
      throw error;
    }
  },
});
