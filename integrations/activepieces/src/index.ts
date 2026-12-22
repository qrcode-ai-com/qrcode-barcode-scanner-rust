// SPDX-License-Identifier: MIT
import { createPiece, PieceAuth } from '@activepieces/pieces-framework';
import { scanImageAction } from './lib/actions/scan-image';

export const qrcodeBarcodeScanner = createPiece({
  displayName: 'QR Code & Barcode Scanner',
  description: 'Read QR codes and barcodes in images with the open-source QR Code AI engine, on your own worker.',
  auth: PieceAuth.None(),
  // The lowest release the piece framework accepts: it raises any lower value to this one.
  minimumSupportedRelease: '0.82.0',
  logoUrl: 'https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/integrations/activepieces/logo.svg',
  authors: ['qrcode-ai-com'],
  // PieceCategory lives in a package the bundle does not need: its value, with the type kept.
  categories: ['CONTENT_AND_FILES'] as Parameters<typeof createPiece>[0]['categories'],
  actions: [scanImageAction],
  triggers: [],
});
