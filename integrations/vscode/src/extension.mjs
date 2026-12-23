// SPDX-License-Identifier: MIT
import * as vscode from 'vscode';
import { Worker } from 'node:worker_threads';
import {
  IMAGE_EXTENSIONS, MAX_FILE_BYTES, explain, foundIn, isSupportedImage, label, reportJson, reportLines, scanOptions,
  summarize,
} from './scan-core.mjs';

export const COMMAND = 'qrcodeBarcodeScanner.scan';
const SECTION = 'qrcodeBarcodeScanner';
const WASM_FILE = 'qrcode-barcode-scanner_bg.wasm';
// The display language of the editor, from l10n/; English where it has no translation.
const t = (message, ...args) => vscode.l10n.t(message, ...args);

let extensionUri = null;
let output = null;
let written = false;
let wasmBytes = null;
const workers = new Set();

export function activate(context) {
  extensionUri = context.extensionUri;
  output = vscode.window.createOutputChannel(t('QR Code & Barcode Scanner'));
  written = false;
  context.subscriptions.push(output, vscode.commands.registerCommand(COMMAND, scanCommand));
}

export function deactivate() {
  for (const worker of workers) worker.terminate();
  workers.clear();
}

const isUri = (value) => value !== null && typeof value === 'object' && typeof value.scheme === 'string' && typeof value.path === 'string';
const baseName = (uri) => uri.path.split('/').pop() || uri.path;

/** Explorer and editor menus pass the clicked file and the selection; the palette passes nothing. */
async function scanCommand(clicked, selection) {
  let targets = Array.isArray(selection) && selection.some(isUri) ? selection.filter(isUri) : isUri(clicked) ? [clicked] : [];
  if (targets.length === 0) {
    const picked = await vscode.window.showOpenDialog({
      title: t('Choose an image to scan for QR codes and barcodes'),
      openLabel: t('Scan'),
      canSelectFiles: true,
      canSelectFolders: false,
      canSelectMany: true,
      defaultUri: vscode.workspace.workspaceFolders?.[0]?.uri,
      filters: { [t('Images')]: IMAGE_EXTENSIONS },
    });
    if (!picked || picked.length === 0) return;
    targets = picked;
  }

  const unsupported = targets.filter((uri) => !isSupportedImage(uri.path));
  if (unsupported.length > 0) {
    const names = label(unsupported.map(baseName).join(', '));
    void vscode.window.showWarningMessage(unsupported.length > 1
      ? t('{0} are not image files this scanner reads. It reads PNG, JPEG, WebP, GIF and uncompressed BMP files.', names)
      : t('{0} is not an image file this scanner reads. It reads PNG, JPEG, WebP, GIF and uncompressed BMP files.', names));
    targets = targets.filter((uri) => isSupportedImage(uri.path));
    if (targets.length === 0) return;
  }

  const settings = vscode.workspace.getConfiguration(SECTION, targets[0]);
  const options = scanOptions(settings.get('profile'), settings.get('budgetMs'));
  const outcome = await vscode.window.withProgress(
    { location: vscode.ProgressLocation.Notification, title: t('Scanning for QR codes and barcodes'), cancellable: true },
    (progress, token) => scanFiles(targets, options, progress, token),
  );
  await present(outcome);
  return outcome;
}

async function loadWasm() {
  wasmBytes ??= await vscode.workspace.fs.readFile(vscode.Uri.joinPath(extensionUri, 'dist', WASM_FILE));
  return wasmBytes;
}

/** One worker thread per command: it compiles the module once and scans the chosen files in turn. */
function startWorker(wasm) {
  const worker = new Worker(vscode.Uri.joinPath(extensionUri, 'dist', 'worker.js').fsPath, { workerData: { wasm } });
  workers.add(worker);
  const pending = new Map();
  let next = 0;
  let ended = null;
  const failAll = (error) => {
    for (const { reject } of pending.values()) reject(error);
    pending.clear();
  };
  worker.on('message', (message) => {
    const waiting = pending.get(message.id);
    if (!waiting) return;
    pending.delete(message.id);
    waiting.resolve(message);
  });
  worker.on('error', failAll);
  worker.on('exit', (code) => {
    workers.delete(worker);
    ended = new Error(t('the scanner stopped (exit code {0})', code));
    failAll(ended);
  });
  return {
    scan(bytes, options) {
      // After its exit event a worker answers nothing: refuse instead of waiting forever.
      if (ended) return Promise.reject(ended);
      next += 1;
      const id = next;
      // A copy with its own buffer: the file bytes may share a pooled buffer that must not move.
      const own = bytes.slice();
      return new Promise((resolve, reject) => {
        pending.set(id, { resolve, reject });
        worker.postMessage({ id, bytes: own, ...options }, [own.buffer]);
      });
    },
    stop() {
      workers.delete(worker);
      return worker.terminate();
    },
  };
}

async function scanFiles(targets, options, progress, token) {
  const results = [];
  let session = null;
  const cancelled = () => token.isCancellationRequested;
  const subscription = token.onCancellationRequested(() => session?.stop());
  try {
    session = startWorker(await loadWasm());
    for (const [index, uri] of targets.entries()) {
      if (cancelled()) break;
      const name = vscode.workspace.asRelativePath(uri, false);
      progress.report({ message: targets.length > 1 ? t('{0} of {1}: {2}', index + 1, targets.length, label(baseName(uri))) : label(baseName(uri)) });
      try {
        const { size } = await vscode.workspace.fs.stat(uri);
        if (size > MAX_FILE_BYTES) {
          throw new Error(t('the file is {0} MiB; this scanner reads files up to {1} MiB', Math.ceil(size / 1048576), MAX_FILE_BYTES / 1048576));
        }
        if (size === 0) throw new Error(t('the file is empty'));
        const bytes = await vscode.workspace.fs.readFile(uri);
        if (cancelled()) break;
        const reply = await session.scan(bytes, options);
        if (reply.ok) results.push({ uri, name, result: reply.result });
        else results.push({ uri, name, error: reply.error.message, kind: reply.error.kind, code: reply.error.code });
      } catch (error) {
        if (cancelled()) break;
        results.push({ uri, name, error: error instanceof Error ? error.message : String(error), code: null });
      }
    }
  } catch (error) {
    // The module could not be read or the worker could not start: nothing was scanned.
    return { options, results, cancelled: cancelled(), failure: error instanceof Error ? error.message : String(error) };
  } finally {
    subscription.dispose();
    await session?.stop();
  }
  return { options, results, cancelled: cancelled(), failure: null };
}

async function copyReports(scanned) {
  const reports = scanned.map((entry) => entry.result.report);
  await vscode.env.clipboard.writeText(reportJson(reports.length > 1 ? reports : reports[0]));
  void vscode.window.showInformationMessage(reports.length > 1
    ? t('Copied {0} engine reports as JSON.', reports.length) : t('Copied the engine report as JSON.'));
}

async function present(outcome) {
  const { results, options } = outcome;
  for (const entry of results) {
    const lines = entry.result ? reportLines(entry.name, entry.result, t)
      : [t('Could not scan {0}', label(entry.name, 4096)), `  ${t('Reason: {0}', label(explain(entry.error, entry.kind, t), 4096))}`];
    // A blank line between two images, and none above the first: it opens on its answer.
    if (written) lines.unshift('');
    for (const line of lines) output.appendLine(line);
    written = true;
  }
  if (outcome.failure) {
    output.appendLine(t('The scanner could not start: {0}', outcome.failure));
    void vscode.window.showErrorMessage(t('The QR code and barcode scanner could not start: {0}', outcome.failure));
    return;
  }
  if (outcome.cancelled) {
    void vscode.window.showInformationMessage(t('Scan cancelled.'));
    return;
  }

  const scanned = results.filter((entry) => entry.result);
  const failed = results.filter((entry) => entry.error);
  for (const entry of failed) {
    void vscode.window.showErrorMessage(t('Could not scan {0}: {1}', label(baseName(entry.uri)), label(explain(entry.error, entry.kind, t), 400)));
  }
  if (scanned.length === 0) return;
  output.show(true);

  const several = scanned.length > 1;
  const codes = scanned.flatMap((entry) => summarize(entry.result.report).codes.map((code) => ({ ...code, file: baseName(entry.uri) })));
  if (codes.length === 0) {
    const cut = scanned.some((entry) => summarize(entry.result.report).budgetExhausted);
    const answer = several
      ? t('No QR code or barcode found in {0} images (profile {1}).', scanned.length, options.profile)
      : t('No QR code or barcode found in {0} (profile {1}).', label(baseName(scanned[0].uri)), options.profile);
    const hint = cut ? t('The time budget stopped this scan: the result may be incomplete.') : '';
    const copy = t('Copy the engine report as JSON');
    // Not awaited: the message can stay on screen, and the command is over.
    void vscode.window.showInformationMessage([answer, hint].filter(Boolean).join(answer.endsWith('.') ? ' ' : ''), copy)
      .then((chosen) => (chosen === copy ? copyReports(scanned) : undefined));
    return;
  }

  const items = codes.map((code) => ({
    label: label(code.text) || t('(empty text)'),
    description: code.format,
    detail: `${several ? `${label(code.file)} · ` : ''}${code.charset === 'unknown' ? t('The text is not exact: the report holds the original bytes.') : t('Select to copy the text.')}`,
    action: 'copy',
    code,
  }));
  items.push(
    { label: '', kind: vscode.QuickPickItemKind.Separator },
    { label: t('Copy the engine report as JSON'), action: 'json' },
    { label: t('Show the scan output'), action: 'output' },
  );
  let title = foundIn(codes.length, label(baseName(scanned[0].uri)), t);
  if (several) {
    title = codes.length === 1 ? t('1 code found in {0} images', scanned.length)
      : t('{0} codes found in {1} images', codes.length, scanned.length);
  }
  const picked = await vscode.window.showQuickPick(items, {
    title,
    placeHolder: t('Select a code to copy its text'),
    matchOnDescription: true,
    matchOnDetail: true,
  });
  if (!picked) return;
  if (picked.action === 'copy') {
    await vscode.env.clipboard.writeText(picked.code.text);
    void vscode.window.showInformationMessage(t('Copied the {0} text.', picked.code.format));
  } else if (picked.action === 'json') {
    await copyReports(scanned);
  } else {
    output.show(false);
  }
}
