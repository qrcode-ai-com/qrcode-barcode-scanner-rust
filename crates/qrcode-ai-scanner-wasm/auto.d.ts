import type { BoundScanner } from './scan.js';

export { isFinal } from './scan.js';
export type {
  AlphaBackgroundOption, AlphaPaletteColor, BoundScanner, ScanFrameInput, ScanOptions, ScanProfile, ScannerModule,
  ScoreCheck, ScorePreset,
} from './scan.js';

/** The package ships one portable module (no SIMD) for every supported engine. */
export type ScannerVariant = 'portable';
/**
 * Why the scanner did not load. A new call can succeed after the first four; the others last.
 *
 * - `loader_import_failed`: the package's JavaScript module did not load.
 * - `asset_network_failed`: the request for the `.wasm` file failed.
 * - `asset_http_failed`: the server answered with an error; `status` holds it.
 * - `asset_read_failed`: the answer stopped before its end.
 * - `wasm_unavailable`: this runtime has no WebAssembly.
 * - `wasm_features_unsupported`: the runtime lacks a WebAssembly feature the module needs.
 * - `binary_invalid`: the bytes are no WebAssembly module, often an HTML page served in its place.
 * - `wasm_validation_failed`: the runtime refused the module; read `cause`.
 * - `wasm_compile_failed`: often a Content Security Policy without `wasm-unsafe-eval`.
 * - `wasm_instantiate_failed`: the module compiled and did not start.
 * - `invalid_options`: an option of the loader has an unknown value.
 */
export type ScannerInitCode = 'invalid_options' | 'wasm_unavailable' | 'wasm_features_unsupported'
  | 'loader_import_failed' | 'asset_network_failed' | 'asset_http_failed'
  | 'asset_read_failed' | 'binary_invalid' | 'wasm_validation_failed' | 'wasm_compile_failed'
  | 'wasm_instantiate_failed';
/**
 * The loaded scanner, frozen: the module's own exports (`scan_image`, `scan_frame`, `version`,
 * `capabilities`), `scan` and `scanFrame` with named options over them, and `variant`.
 */
export type LoadedScanner = typeof import('./qrcode-barcode-scanner.js') & Readonly<BoundScanner>
  & { readonly variant: ScannerVariant };
/**
 * Options of `createScannerLoader()`, for a page that serves the `.wasm` file from its own address.
 * `loadScanner()` needs none.
 */
export interface ScannerLoaderOptions {
  /** 'compatible' is the pre-0.11 name of the same no-SIMD feature set; any other value is `invalid_options`. */
  variant?: 'auto' | 'portable' | 'compatible';
  /**
   * Address of the `.wasm` file. Default: the file beside this module. Serve the one of the same
   * exact package version.
   */
  wasmUrl?: string | URL;
}
/**
 * What a loader rejects with when the scanner does not load. Offer a new attempt when `retryable`
 * is true.
 *
 * ```ts
 * try {
 *   await loadScanner();
 * } catch (error) {
 *   if (error instanceof ScannerInitError && error.retryable) showTryAgain();
 * }
 * ```
 */
export declare class ScannerInitError extends Error {
  readonly code: ScannerInitCode;
  /** null with `invalid_options` only: no module was chosen. */
  readonly variant: ScannerVariant | null;
  /**
   * `true` for `loader_import_failed`, `asset_network_failed`, `asset_http_failed` and
   * `asset_read_failed`: the loader did not keep this failure, so calling it again starts a
   * fresh attempt. `false` for every other code, which the loader keeps.
   */
  readonly retryable: boolean;
  /** HTTP status of the answer, with `asset_http_failed` only. */
  readonly status?: number;
  /** The error behind this one, when the runtime gave one. */
  readonly cause?: unknown;
  constructor(code: ScannerInitCode, variant: ScannerVariant | null, cause?: unknown, status?: number);
}
/** `simd` is diagnostic only: the portable module does not need it. */
export declare function scannerCapabilities(): { wasm: boolean; simd: boolean; baseline: boolean };
/**
 * A loader with its own state. Concurrent calls share one Promise, and a loaded scanner is
 * kept. A rejection whose `retryable` is `false` is kept as well; a retryable one reaches
 * every caller already waiting, then the next call starts a fresh attempt. Nothing retries by
 * itself.
 */
export declare function createScannerLoader(options?: ScannerLoaderOptions): () => Promise<LoadedScanner>;
/** The package's shared loader: `createScannerLoader()` with no option. */
export declare const loadScanner: () => Promise<LoadedScanner>;
