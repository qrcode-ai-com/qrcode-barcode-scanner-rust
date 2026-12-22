#!/usr/bin/env node
// SPDX-License-Identifier: MIT
import { serveStdio, StdioServerTransport } from "@modelcontextprotocol/server/stdio";
import { ADAPTER_VERSION, createScannerServer, limitsFromEnvironment } from "./server.mjs";

const HELP = `QR Code & Barcode Scanner, MCP server ${ADAPTER_VERSION}.

An MCP client starts this command without arguments and speaks to it on stdin and stdout.
Tools: scan_file reads an image file of the open project; scan_image reads base64 image bytes.

  qrscan-mcp --version   load the scanner engine and print both versions
  qrscan-mcp --help      print this text

Environment variables:
  QRSCAN_MCP_ALLOWED_DIRECTORIES  the only folders scan_file may read, absolute, separated like PATH; empty: none
  QRSCAN_MCP_FILE_ACCESS          off removes scan_file; workspace, the default, reads the open project
  QRSCAN_MCP_MAX_INPUT_BYTES      lower the size limit of one image (default 8388608)
  QRSCAN_MCP_MAX_DIMENSION        lower the limit of one side, in pixels (default 4096)
  QRSCAN_MCP_MAX_PIXELS           lower the limit of one image, in pixels (default 16000000)
  QRSCAN_MCP_MAX_CONCURRENT       lower the number of scans at once (default 2)
`;

function serve() {
  const limits = limitsFromEnvironment();
  const transport = new StdioServerTransport(process.stdin, process.stdout, { maxBufferSize: 12 * 1024 * 1024 });
  const handle = serveStdio(() => createScannerServer(limits), { legacy: "serve", transport, maxSubscriptions: 4, onerror: () => process.stderr.write("qrscan-mcp: MCP transport error\n") });
  // The SDK closes its transport abstraction without destroying Node's pipe.
  // End the actual IO too, so a peer holding stdin open cannot keep it alive.
  const sdkClose = transport.onclose;
  transport.onclose = () => { sdkClose?.(); process.stdin.destroy(); process.stdout.end(); };
  const sdkError = transport.onerror;
  transport.onerror = (error) => {
    process.exitCode = 1;
    sdkError?.(error);
    handle.close().catch(() => { process.stdin.destroy(); process.stdout.end(); });
  };
  for (const signal of ["SIGINT", "SIGTERM"]) process.once(signal, () => { handle.close().catch(() => { process.exitCode = 1; }); });
}

try {
  const [argument, ...rest] = process.argv.slice(2);
  if (rest.length > 0 || (argument !== undefined && argument !== "--version" && argument !== "--help")) throw new Error("Only --version and --help are supported; configure the server through QRSCAN_MCP_* environment variables, listed by --help");
  if (process.env.NAPI_RS_NATIVE_LIBRARY_PATH) throw new Error("NAPI_RS_NATIVE_LIBRARY_PATH overrides are unsupported; use the pinned registry native package");
  process.env.NAPI_RS_ENFORCE_VERSION_CHECK = "1";
  if (argument === "--help") process.stdout.write(HELP);
  else if (argument === "--version") process.stdout.write(`qrscan-mcp ${ADAPTER_VERSION}, scanner engine ${(await import("@qrcode-ai-com/qrcode-barcode-scanner")).version()}\n`);
  else serve();
} catch (error) {
  process.stderr.write(`qrscan-mcp: ${error.message}\n`);
  process.exitCode = 1;
}
