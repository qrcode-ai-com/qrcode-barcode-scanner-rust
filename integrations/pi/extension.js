// SPDX-License-Identifier: MIT
// Pi extension: registers the scanner's MCP server for the session. Pi installs the server with this
// package, as its one dependency, so nothing is downloaded when a session starts. Pi keeps no
// registration between loads, so this runs on every load; a server named `qrscan` in the user's
// mcp.json takes precedence. The skill comes from this package's `skills/` folder.
import { createRequire } from "node:module";

const server = createRequire(import.meta.url).resolve("@qrcode-ai-com/qrcode-barcode-scanner-mcp/src/cli.mjs");

export default function (pi) {
  pi.registerMcpServer("qrscan", {
    command: "node",
    args: [server],
    description: "QR Code & Barcode Scanner: read QR codes and barcodes in images, locally",
    // Pi declares no MCP tool to the model by default. This one is what the package is for.
    toolExposure: { scan_file: "direct" },
  });
}
