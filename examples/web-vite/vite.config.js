import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import { defineConfig } from 'vite';
import { languagePages } from './pages.js';

const PACKAGE = '@qrcode-ai-com/qrcode-barcode-scanner-wasm';

// The engine is licensed MIT AND Apache-2.0 AND ISC, and its package carries the GS1 NOTICE. The built
// page serves the package's WebAssembly module, so it serves those three files beside it, and the
// notices of the reader code derived from other projects, named .txt so that a browser shows them.
// The dev server answers the same addresses.
const LICENSE_FILES = {
  'LICENSE.txt': 'LICENSE',
  'LICENSE-APACHE-2.0.txt': 'LICENSE-APACHE-2.0',
  'NOTICE.txt': 'NOTICE',
  'THIRD-PARTY.txt': 'THIRD-PARTY.md',
};

function packageLicenses() {
  const root = dirname(createRequire(import.meta.url).resolve(PACKAGE));
  const read = (name) => readFileSync(join(root, LICENSE_FILES[name]));
  return {
    name: 'package-licenses',
    configureServer(server) {
      server.middlewares.use((req, res, next) => {
        const name = (req.url ?? '').split('?')[0].split('/').pop();
        if (!Object.hasOwn(LICENSE_FILES, name)) return next();
        res.setHeader('Content-Type', 'text/plain; charset=utf-8');
        res.end(read(name));
      });
    },
    generateBundle() {
      for (const name of Object.keys(LICENSE_FILES)) {
        this.emitFile({ type: 'asset', fileName: name, source: read(name) });
      }
    },
  };
}

export default defineConfig({
  plugins: [languagePages(), packageLicenses()],
  // The scanner package finds its .wasm file next to its own modules, through import.meta.url.
  // A copy pre-bundled by the dev server would not be next to that file, so leave it as it is.
  optimizeDeps: {
    exclude: [PACKAGE],
  },
  // The worker is a module worker in the built page too.
  worker: {
    format: 'es',
  },
});
