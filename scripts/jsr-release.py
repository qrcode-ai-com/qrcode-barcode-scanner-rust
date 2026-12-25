#!/usr/bin/env python3
"""Stage, check and read back the JSR package; never build the scanner.

JSR serves the npm browser package of the same version, repacked by
distribution/jsr/stage-jsr-package.py, so npm must serve that version first. The tag is jsr-vX.Y.Z,
on a commit whose staging script already pins it. `stage` writes the package folder and the digest
of its files. The later steps take that folder: `qualify` runs JSR's own dry run and reads the
sample codes with Deno, `inspect` makes the stage again from npm in the publishing job and compares
every byte, `registry` compares the folder with what jsr.io lists, and `consume` downloads each
public file and reads the sample codes with the public version.
"""

from __future__ import annotations

import argparse
import importlib.util
import json
import os
import re
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def load(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


# A compiled copy in distribution/jsr would stop check-packaging-recipes.py, which reads that folder.
sys.dont_write_bytecode = True
# The environment, repository and download checks are the ones of the MCP server's release.
npm = load("mcp_release", Path(__file__).with_name("mcp-release.py"))
jsr = load("stage_jsr_package", ROOT / "distribution/jsr/stage-jsr-package.py")
require = npm.require

ENVIRONMENT = "jsr"
TAG = "jsr-v"
PUBLIC = f"https://jsr.io/{jsr.NAME}"
API = "https://api.jsr.io/scopes/{}/packages/{}/versions/{}".format(*jsr.NAME.removeprefix("@").split("/"), jsr.VERSION)
# The WebAssembly module alone is larger than the limit of the shared download.
FILE_LIMIT = 16 * 1024 * 1024
# How long a version JSR accepted is read again while it is absent or shows no signature.
READBACK_SECONDS = 5 * 60
# One Deno, checked by its bytes: the publishing job runs no installer.
DENO = "https://github.com/denoland/deno/releases/download/v2.9.9/deno-x86_64-unknown-linux-gnu.zip"
DENO_SHA256 = "96d071a7efe3104f3aab665ea4cfd7be8268a9b0e1ecdb4648b0108da91dd909"
SAMPLE = ROOT / "fixtures/symbology/mixed-code128-qr.png"
CODES = (("qr_code", "https://qrc-ai.com/76xMa"), ("code128", "STOCK-4827"))
# JSR gives its points for documented symbols from this share up.
DOCUMENTED = 0.8


class Pending(ValueError):
    """The registry does not show the whole version yet."""


def gate(ref: str) -> str:
    require(re.fullmatch(npm.SEMVER, jsr.VERSION) is not None, "the version must be a release SemVer")
    if ref.startswith("refs/tags/"):
        require(ref == f"refs/tags/{TAG}{jsr.VERSION}", f"the tag must be {TAG}{jsr.VERSION}, the version the staging script pins")
    return jsr.VERSION


def protected_environment(get=npm.fetch) -> dict:
    return npm.protected_environment(get, ENVIRONMENT, f"{TAG}*")


def publishing_preflight(ref: str, event: str, mode: str, context: dict | None = None, get=npm.fetch) -> bool:
    gate(ref)
    requested = ref.startswith(f"refs/tags/{TAG}") and (event == "push" or (event == "workflow_dispatch" and mode == "publish"))
    if requested:
        npm.repository_context(context)
        protected_environment(get)
    return requested


def read(folder: Path) -> dict:
    """The files of a stage, as {path: bytes}."""
    require(folder.is_dir() and not folder.is_symlink(), f"{folder} is not a stage")
    files = {}
    for path in sorted(folder.rglob("*")):
        require(path.is_file() and not path.is_symlink(), f"the stage holds {path.name}, which is not a regular file")
        files[path.relative_to(folder).as_posix()] = path.read_bytes()
    return files


def digest(files: dict) -> str:
    return npm.sha("".join(f"{npm.sha(files[path])}  {path}\n" for path in sorted(files)).encode())


def listing(files: dict) -> dict:
    """What JSR receives, written as it lists the files of a version."""
    return {f"/{path}": {"size": len(files[path]), "checksum": f"sha256-{npm.sha(files[path])}"}
            for path in json.loads(files["jsr.json"])["publish"]["include"]}


def stage(out: Path, github_output: Path | None, download=jsr.download) -> str:
    files = jsr.stage(out, download())
    value = digest(files)
    if github_output:
        with github_output.open("a") as handle:
            handle.write(f"sha256={value}\n")
    print(json.dumps({"package": jsr.NAME, "version": jsr.VERSION, "files": len(listing(files)), "sha256": value}))
    return value


def inspect(folder: Path, expected: str, download=jsr.download) -> dict:
    require(re.fullmatch(r"[a-f0-9]{64}", expected) is not None, "the expected digest must be a SHA-256")
    files = read(folder)
    require(digest(files) == expected, "the stage differs from the one the stage job checked")
    made = jsr.staged(download(), (jsr.HERE / "PAGE.md").read_bytes())
    require(files == made, "the stage is not made from the npm package and the page of this commit")
    return files


def deno(out: Path) -> None:
    """Write the pinned Deno program into OUT."""
    with urllib.request.urlopen(DENO, timeout=120) as response:
        archive = response.read()
    require(npm.sha(archive) == DENO_SHA256, "the Deno archive is not the pinned one")
    out.mkdir(parents=True, exist_ok=False)
    (out / "deno.zip").write_bytes(archive)
    with zipfile.ZipFile(out / "deno.zip") as opened:
        opened.extract("deno", out)
    (out / "deno").chmod(0o755)
    print(subprocess.check_output([str(out / "deno"), "--version"], text=True).strip())


def documented(report: dict) -> tuple:
    """(documented, all) symbols of a `deno doc --json` report, counted as JSR counts them: every public
    declaration of each entry point, without the implementation of an overloaded function."""
    done = total = 0
    for entry in report["nodes"].values():
        for symbol in entry.get("symbols", []):
            rows = [row for row in symbol["declarations"] if row["declarationKind"] != "private" and row["kind"] != "reference"]
            overloaded = len(rows) > 1 and all(row["kind"] == "function" for row in rows)
            for row in rows:
                if overloaded and (row.get("def") or {}).get("hasBody"):
                    continue
                total += 1
                done += bool(row.get("jsDoc"))
    return done, total


def reads_sample(program: Path, options: list, module: str, cwd: Path) -> None:
    """Read both codes of the sample in the three profiles, through distribution/jsr/scan-with-deno.mjs."""
    reports = cwd / "reports"
    command = [str(program), "run", "--allow-read", f"--allow-write={reports}", *options, str(jsr.HERE / "scan-with-deno.mjs"), str(SAMPLE), str(reports), module]
    printed = subprocess.check_output(command, cwd=cwd, text=True, timeout=300, env={**os.environ, "DENO_DIR": str(cwd / "deno")}).splitlines()
    codes = " ".join(f"{symbology}:{text}" for symbology, text in CODES)
    require(printed == [f"{profile} {codes}" for profile in ("fast", "frame", "full")], f"the package read {printed}")


def page_example(page: str) -> str:
    """The first JavaScript example of the page JSR shows."""
    found = re.search(r"^```js\n(.*?)^```$", page, re.M | re.S)
    require(found is not None, "the page has no JavaScript example")
    return found[1]


def qualify(folder: Path, program: Path) -> None:
    files = read(folder)
    subprocess.run([str(program), "publish", "--dry-run", "--allow-dirty"], cwd=folder, check=True, timeout=300)
    entries = [str(folder / path) for path in json.loads(files["jsr.json"])["exports"].values()]
    done, total = documented(json.loads(subprocess.check_output([str(program), "doc", "--json", *entries], cwd=folder, text=True, timeout=300)))
    print(f"documented symbols: {done} of {total}")
    if done < DOCUMENTED * total:
        print(f"::warning::{done} of {total} exported symbols are documented; JSR gives its points from {DOCUMENTED:.0%}")
    with tempfile.TemporaryDirectory(prefix="qrscan-jsr-qualify-") as temporary:
        cwd = Path(temporary).resolve()
        reads_sample(program, [], (folder / "qrcode-barcode-scanner.js").as_uri(), cwd)
        # The first example of the page, with the staged files behind the name `deno add` writes.
        (cwd / "scan.js").write_text(page_example(files["README.md"].decode()))
        (cwd / "map.json").write_text(json.dumps({"imports": {f"{jsr.NAME}/auto": (folder / "auto.js").as_uri()}}))
        printed = subprocess.check_output([str(program), "run", "--import-map=map.json", "--allow-read", "scan.js", str(SAMPLE)], cwd=cwd, text=True, timeout=300)
        require(printed.splitlines() == [" ".join(code) for code in CODES], f"the example of the page printed {printed!r}")
    print("dry run accepted; the package and the example of its page read both sample codes")


def answer(get, url: str) -> dict | None:
    """The JSON of URL, or None where the registry answers 404."""
    try:
        return json.loads(get(url))
    except urllib.error.HTTPError as error:
        error.close()
        if error.code != 404:
            raise
        return None


def registry_probe(folder: Path, out: Path, uploaded: bool = False, get=npm.fetch) -> str:
    """`missing` or `present`. A public version with other files is refused: JSR replaces none."""
    files = read(folder)
    receipt = {"schema": 1, "package": jsr.NAME, "version": jsr.VERSION, "files": listing(files)}
    served = answer(get, f"{PUBLIC}/{jsr.VERSION}_meta.json")
    if served is None:
        if uploaded:
            raise Pending(f"jsr.io does not list {jsr.VERSION} yet")
        npm.write_json(out, {**receipt, "outcome": "MISSING", "uploaded": False})
        return "missing"
    require(served.get("manifest") == receipt["files"], f"jsr.io serves other files as {jsr.VERSION}; a published version is never replaced")
    signature = (answer(get, API) or {}).get("rekorLogId")
    if uploaded and not signature:
        raise Pending(f"JSR shows no signature for {jsr.VERSION} yet")
    npm.write_json(out, {**receipt, "outcome": "PUBLISHED_AND_SIGNED" if uploaded else "EXISTING_MATCH_NO_UPLOAD", "uploaded": uploaded, "signature": f"https://search.sigstore.dev/?logIndex={signature}" if signature else None})
    return "present"


def registry_after_upload(folder: Path, out: Path, *, get=npm.fetch, clock=time.monotonic, sleep=time.sleep, say=npm.progress) -> str:
    # JSR signs after the upload, and its API answer is cached for a minute.
    deadline = clock() + READBACK_SECONDS
    while True:
        try:
            return registry_probe(folder, out, uploaded=True, get=get)
        except Pending as pending:
            require(clock() < deadline, f"{pending}, {READBACK_SECONDS // 60} minutes after the upload. JSR takes a version once: read its page before a rerun, which uploads nothing when the files are there.")
            say(f"{pending}; read again in 10 s")
            sleep(10)


def consume(folder: Path, program: Path, get=npm.fetch) -> None:
    """Download every public file, then read the sample codes with the public version."""
    files = read(folder)
    for path in listing(files):
        require(get(f"{PUBLIC}/{jsr.VERSION}{path}", FILE_LIMIT) == files[path[1:]], f"jsr.io serves another {path[1:]}")
    with tempfile.TemporaryDirectory(prefix="qrscan-jsr-consume-") as temporary:
        # Deno holds back a version younger than a day unless it is told not to.
        reads_sample(program, ["--minimum-dependency-age=0", "--allow-net=jsr.io"], f"jsr:{jsr.NAME}@{jsr.VERSION}", Path(temporary).resolve())
    print(f"{len(listing(files))} public files are the checked ones, and jsr:{jsr.NAME}@{jsr.VERSION} reads both sample codes")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    commands = parser.add_subparsers(dest="command", required=True)
    check = commands.add_parser("gate")
    check.add_argument("--ref", required=True)
    check.add_argument("--environment", choices=[ENVIRONMENT])
    preflight = commands.add_parser("preflight")
    preflight.add_argument("--ref", required=True)
    preflight.add_argument("--event", required=True)
    preflight.add_argument("--mode", choices=["inspect", "publish"], required=True)
    preflight.add_argument("--github-output", type=Path, required=True)
    staging = commands.add_parser("stage")
    staging.add_argument("--out", type=Path, required=True)
    staging.add_argument("--github-output", type=Path)
    tool = commands.add_parser("deno")
    tool.add_argument("--out", type=Path, required=True)
    for name in ("qualify", "consume"):
        reading = commands.add_parser(name)
        reading.add_argument("folder", type=Path)
        reading.add_argument("--deno", type=Path, required=True)
    inspecting = commands.add_parser("inspect")
    inspecting.add_argument("folder", type=Path)
    inspecting.add_argument("--sha256", required=True)
    probe = commands.add_parser("registry")
    probe.add_argument("folder", type=Path)
    probe.add_argument("--out", type=Path, required=True)
    probe.add_argument("--uploaded", action="store_true")
    args = parser.parse_args()
    if args.command == "gate":
        if args.environment:
            npm.repository_context()
        gate(args.ref)
        if args.environment:
            protected_environment()
    elif args.command == "preflight":
        requested = publishing_preflight(args.ref, args.event, args.mode)
        with args.github_output.open("a") as handle:
            handle.write(f"publish_allowed={str(requested).lower()}\n")
    elif args.command == "stage":
        stage(args.out.resolve(), args.github_output)
    elif args.command == "deno":
        deno(args.out.resolve())
    elif args.command == "qualify":
        qualify(args.folder.resolve(), args.deno.resolve())
    elif args.command == "inspect":
        inspect(args.folder, args.sha256)
    elif args.command == "registry":
        readback = registry_after_upload if args.uploaded else registry_probe
        print(readback(args.folder, args.out))
    elif args.command == "consume":
        consume(args.folder.resolve(), args.deno.resolve())


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, KeyError, zipfile.BadZipFile, subprocess.SubprocessError, jsr.Refused) as error:
        print(f"jsr-release: {error}", file=sys.stderr)
        sys.exit(1)
