// SPDX-License-Identifier: MIT
// Which local files scan_file may read. Three modes, decided once at startup:
//   operator   QRSCAN_MCP_ALLOWED_DIRECTORIES names the folders. Nothing else is readable.
//   workspace  nothing is set. The client's MCP roots are readable; without roots, the folder the
//              server started in, when it is a project folder. Never a home folder, its hidden folders
//              and application data, a system folder or the root of a disk.
//   off        QRSCAN_MCP_FILE_ACCESS=off, or an empty list of folders. The server takes image bytes only.
import { constants, existsSync, realpathSync, statSync } from "node:fs";
import { lstat, open, realpath, stat } from "node:fs/promises";
import { homedir, userInfo } from "node:os";
import { basename, delimiter, dirname, isAbsolute, join, parse, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

const ALLOWED_DIRECTORIES = "QRSCAN_MCP_ALLOWED_DIRECTORIES";
const FILE_ACCESS = "QRSCAN_MCP_FILE_ACCESS";
const MAX_DIRECTORIES = 16;
export const MAX_PATH = 4096;
// A folder that holds one of these is a project, and so are the folders under it.
const REPOSITORY = [".git", ".hg", ".jj", ".svn"];
// First-level folders of a home folder that hold application data, not projects.
const APPLICATION_DATA = ["Library", "AppData"];
// Folders of macOS and Linux that hold the system: its settings, its devices and its applications' data.
const SYSTEM = process.platform === "win32" ? [] : ["/System", "/Library", "/etc", "/dev", "/proc", "/sys", "/boot"];
// Folders that hold the other disks, the accounts or the programs. They are not a project, a folder in them can be.
const HOLDERS = process.platform === "win32" ? [] : ["/Volumes", "/mnt", "/media", "/run", "/run/media", "/Users", "/home", "/private", "/usr", "/var"];

/**
 * The value of a setting, or undefined when it is absent or empty. A client that installs this server
 * from the MCP Registry writes an empty string for each optional variable its user leaves blank.
 */
export const setting = (env, name) => env[name] === "" ? undefined : env[name];

/** A refusal with a stable code and a message that may be shown to anyone. */
export class Refusal extends Error {
  constructor(code, message) { super(message); this.code = code; }
}

/** True when the resolved `candidate` is the resolved `directory` or lies under it. */
function within(directory, candidate) {
  const path = relative(directory, candidate);
  return path === "" || (path !== ".." && !path.startsWith(`..${sep}`) && !isAbsolute(path));
}

const isRoot = (path) => parse(path).root === path;
const directoryAt = (path) => { try { const real = realpathSync.native(path); return statSync(real).isDirectory() ? real : null; } catch { return null; } };
// The same folder has one device and inode, however its path is written. Undefined when it cannot be read.
const identity = (path) => { try { const { dev, ino } = statSync(path, { bigint: true }); return `${dev}:${ino}`; } catch { return undefined; } };
const inRepository = (path) => REPOSITORY.some((name) => existsSync(join(path, name)));

/** The home folders of this account: the one HOME names and the one the system records. */
function homeFolders() {
  const found = [];
  for (const read of [homedir, () => userInfo().homedir]) {
    let path;
    try { path = read(); } catch { continue; }
    const real = path ? directoryAt(path) : null;
    if (real !== null && !isRoot(real) && !found.includes(real)) found.push(real);
  }
  return found;
}

/**
 * Judges folders the operator did not name, by what they are: macOS shows the user's disk a second time
 * under /System/Volumes/Data, and a mount can show any folder again elsewhere.
 */
function folderJudge() {
  const homes = homeFolders().map((path) => ({ id: identity(path), parts: path.slice(parse(path).root.length).split(sep) })).filter(({ id }) => id !== undefined);
  const [system, holders] = [SYSTEM, HOLDERS].map((paths) => paths.map(directoryAt).filter((path) => path !== null));
  /** A disk root, a home folder, or a folder that leads to one through the last parts of its path. */
  const tooWide = (path) => {
    const id = identity(path);
    return id === undefined || isRoot(path) || homes.some((home) => home.id === id
      || home.parts.some((_, index) => home.id === identity(join(path, ...home.parts.slice(index)))));
  };
  /** The names that lead from the home folder to `path`, or null when it is not in one. */
  const belowHome = (path) => {
    const names = [];
    for (let current = path; !isRoot(current); current = dirname(current)) {
      const id = identity(current);
      if (homes.some((home) => home.id === id)) return names;
      names.unshift(basename(current));
    }
    return null;
  };
  /** A mounted disk, or a folder of disks, accounts or programs. A project mounted there by a container holds its repository. */
  const isShared = (path) => (holders.includes(path) || statSync(path).dev !== statSync(dirname(path)).dev) && !inRepository(path);
  /** Never read unless the operator names it, whoever asks. */
  const isReserved = (path, below) => tooWide(path) || (below === null
    ? system.some((folder) => within(folder, path)) || isShared(path)
    : below[0].startsWith(".") || APPLICATION_DATA.includes(below[0]));
  /** A folder at least two levels under home, or one in a repository. */
  const isProject = (path) => {
    const below = belowHome(path);
    if (isReserved(path, below)) return false;
    if (below !== null && below.length > 1) return true;
    for (let current = path; !tooWide(current); current = dirname(current)) if (inRepository(current)) return true;
    return false;
  };
  const isShareable = (path) => !isReserved(path, belowHome(path));
  return { isProject, isShareable };
}

/**
 * The directories the operator names, resolved once at startup and separated like PATH.
 * A wrong entry stops the server: it never widens or drops silently.
 */
function operatorDirectories(value) {
  const entries = value.split(delimiter);
  if (entries.length > MAX_DIRECTORIES) throw new Error(`${ALLOWED_DIRECTORIES} lists more than ${MAX_DIRECTORIES} directories`);
  const directories = [];
  entries.forEach((entry, index) => {
    const position = `${ALLOWED_DIRECTORIES} entry ${index + 1}`;
    if (entry === "" || entry.includes("\0") || !isAbsolute(entry)) throw new Error(`${position} must be an absolute directory path`);
    const real = directoryAt(entry);
    if (real === null) throw new Error(`${position} must be an existing directory`);
    if (isRoot(real)) throw new Error(`${position} must not be a filesystem root`);
    if (!directories.includes(real)) directories.push(real);
  });
  return directories;
}

/** The file access of this process: { mode, directories }, directories being the operator's or the project it started in. */
export function fileAccessFromEnvironment(env = process.env, workingDirectory = () => process.cwd()) {
  const mode = setting(env, FILE_ACCESS);
  const named = setting(env, ALLOWED_DIRECTORIES);
  if (mode !== undefined && mode !== "workspace" && mode !== "off") throw new Error(`${FILE_ACCESS} must be workspace or off`);
  if (named !== undefined) {
    if (mode === "off") throw new Error(`${FILE_ACCESS} is off, so ${ALLOWED_DIRECTORIES} must not be set`);
    return Object.freeze({ mode: "operator", directories: Object.freeze(operatorDirectories(named)) });
  }
  // An empty list names no folder. It stopped the servers up to 0.3.7, so on its own it never opens the
  // project. The MCP Registry entry sets workspace beside the list its user leaves blank.
  if (mode === "off" || (mode === undefined && env[ALLOWED_DIRECTORIES] === "")) return Object.freeze({ mode: "off", directories: Object.freeze([]) });
  let started = null;
  try { started = directoryAt(workingDirectory()); } catch { /* the folder was removed */ }
  return Object.freeze({ mode: "workspace", directories: Object.freeze(started !== null && folderJudge().isProject(started) ? [started] : []) });
}

/** The readable folders among a client's MCP roots. The list comes from the client: every entry is judged. */
export async function directoriesFromRoots(roots) {
  const { isShareable } = folderJudge();
  const directories = [];
  for (const root of roots.slice(0, 256)) {
    if (directories.length === MAX_DIRECTORIES) break;
    try {
      const url = new URL(root.uri);
      if (url.protocol !== "file:") continue;
      const real = await realpath(fileURLToPath(url));
      if ((await stat(real)).isDirectory() && isShareable(real) && !directories.includes(real)) directories.push(real);
    } catch { /* not a local folder: nothing to read there */ }
  }
  return directories;
}

/**
 * The nearest existing parent of a missing path, resolved: where that path would have been. Null behind
 * a broken link: its target is somewhere else, and that it is absent there is not for the caller to learn.
 */
async function existingParent(path) {
  for (let current = path; ; current = dirname(current)) {
    try { return await realpath(current); } catch {
      if (dirname(current) === current || await lstat(current).then((entry) => entry.isSymbolicLink(), () => false)) return null;
    }
  }
}

const denied = (directories) => new Refusal("QRSMCP_PATH_DENIED", `Path is not inside an allowed directory. Allowed: ${directories.join(", ")}`);
const unreadable = () => new Refusal("QRSMCP_FILE", "No readable, nonempty regular file at that path");

/** The resolved path of a file inside `directories`. Links are followed first, then judged. */
async function locate(path, directories) {
  // On Windows a \\server or \\.\ path reaches the network or a device as soon as it is opened.
  if (process.platform === "win32" && /^[\\/]{2}/.test(path) && !directories.some((directory) => within(directory, path))) throw denied(directories);
  let real;
  try { real = await realpath(path); } catch {
    const parent = await existingParent(path);
    throw parent !== null && directories.some((directory) => within(directory, parent)) ? unreadable() : denied(directories);
  }
  if (!directories.some((directory) => real !== directory && within(directory, real))) throw denied(directories);
  return real;
}

/** What a file that is no PNG, JPEG, WebP or GIF looks like, or null when it may be one of them. */
export function notAnImage(head) {
  const ascii = head.toString("latin1");
  if (ascii.startsWith("\x89PNG\r\n\x1a\n") || ascii.startsWith("\xff\xd8\xff") || /^GIF8[79]a/.test(ascii) || /^RIFF[^]{4}WEBP/.test(ascii)) return null;
  if (/^[^]{4}ftyp(heic|heix|heim|heis|hevc|hevx|mif1|msf1)/.test(ascii)) return "a HEIC photo";
  if (/^[^]{4}ftypavi[fs]/.test(ascii)) return "an AVIF image";
  if (ascii.startsWith("%PDF")) return "a PDF document";
  if (ascii.startsWith("BM")) return "a BMP image";
  if (ascii.startsWith("II*\0") || ascii.startsWith("MM\0*")) return "a TIFF image";
  if (/^\s*<(\?xml|svg|!DOCTYPE svg)/i.test(ascii)) return "an SVG or XML document";
  return "not an image";
}

/**
 * Read one image file whose resolved path lies inside `directories`. Every path that resolves
 * outside gets the same answer, existing or not, so a refusal never tells what exists elsewhere.
 * A relative path is accepted only when `relativePaths` is set, and is looked up in each directory.
 */
export async function imageFromFile(requested, directories, maxBytes, { relativePaths = false } = {}) {
  if (requested.length > MAX_PATH || requested.includes("\0") || !(relativePaths || isAbsolute(requested))) {
    throw new Refusal("QRSMCP_PATH", `Path must be ${relativePaths ? "" : "absolute and "}at most ${MAX_PATH} characters${relativePaths ? ", without a NUL character" : ""}`);
  }
  const candidates = isAbsolute(requested) ? [resolve(requested)] : directories.map((directory) => resolve(directory, requested));
  let path, real, refusal;
  for (path of candidates) {
    try { real = await locate(path, directories); break; }
    // A file missing from an allowed directory says more than a path that leaves one.
    catch (error) { if (refusal === undefined || error.code === "QRSMCP_FILE") refusal = error; }
  }
  if (real === undefined) throw refusal;
  // Only a regular file is ever opened: opening a pipe or a device can block or act.
  const assertReadable = (file) => {
    if (!file.isFile() || file.size === 0n) throw unreadable();
    if (file.size > BigInt(maxBytes)) throw new Refusal("QRSMCP_INPUT_LIMIT", `File exceeds ${maxBytes} bytes`);
  };
  assertReadable(await stat(real, { bigint: true }).catch(() => { throw unreadable(); }));
  let handle;
  // The resolved path has no link left to follow. The flags cover a file replaced since it was judged.
  try { handle = await open(real, constants.O_RDONLY | (constants.O_NOFOLLOW ?? 0) | (constants.O_NONBLOCK ?? 0)); } catch { throw unreadable(); }
  try {
    const opened = await handle.stat({ bigint: true });
    assertReadable(opened);
    // The path was judged before the open: it must still lead to the same place, and the open file be the one there.
    let current;
    try { current = await realpath(path) === real ? await stat(real, { bigint: true }) : null; } catch { current = null; }
    if (current === null || current.dev !== opened.dev || current.ino !== opened.ino) throw denied(directories);
    const size = Number(opened.size);
    const bytes = Buffer.allocUnsafe(size + 1);
    let length = 0;
    const readTo = async (end) => {
      while (length < end) {
        const { bytesRead } = await handle.read(bytes, length, end - length, length);
        if (bytesRead === 0) break;
        length += bytesRead;
      }
    };
    // The first bytes tell an image from any other file: nothing else is read of a file that is not one.
    await readTo(Math.min(size, 32));
    const other = notAnImage(bytes.subarray(0, length));
    if (other !== null) throw new Refusal("QRS-001", `The file is ${other}. Supported formats: PNG, JPEG, WebP, GIF`);
    await readTo(bytes.length);
    // One byte more or less than announced: the file changed while it was read.
    if (length !== size) throw unreadable();
    return bytes.subarray(0, size);
  } finally { await handle.close(); }
}
