#!/usr/bin/env python3
"""Pack, inspect and read back the Pi package; never build the scanner.

The package has its own version, its tag (pi-vX.Y.Z) and its protected environment. It holds the
files of integrations/pi and the agent skill of this repository, and installs the published MCP
server. `stage` lays those files out as npm will pack them. `pack` packs them once and records the
archive in a receipt. The later steps take that archive: `consume` installs it in a real Pi,
`inspect` checks it again in the publishing job, `registry` compares it with what npm serves.
"""

from __future__ import annotations

import argparse
import importlib.util
import json
import re
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
# The environment, registry and readback checks are the ones of the MCP server's release.
SPEC = importlib.util.spec_from_file_location("mcp_release", Path(__file__).with_name("mcp-release.py"))
npm = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(npm)
require = npm.require

PACKAGE = "@qrcode-ai-com/pi-qrcode-barcode-scanner"
SERVER = npm.PACKAGE
FOLDER = "integrations/pi"
SKILL = "skills/qrcode-barcode-scanner"
ENVIRONMENT = "npm-pi"
TAG = "pi-v"
HOST = f"{FOLDER}/test/pi-host.mjs"
# The gallery's preview of the package: a player whose first picture is a public file of this repository, and the film
# of the agents, a light copy in the repository of the organization. The gallery plays a file, not a YouTube address.
PREVIEW = f"https://raw.githubusercontent.com/{npm.REPOSITORY}/main/docs/assets/brand/examples-mixed-dark.png"
FILM = "https://github.com/qrcode-ai-com/.github/raw/refs/heads/main/profile/assets/film-agents.mp4"


def sources(root: Path = ROOT) -> dict:
    """Each path of the archive and the reviewed file it holds. The skill keeps its own folder."""
    own = ("CHANGELOG.md", "LICENSE", "README.md", "extension.js", "package.json")
    skill = sorted(path.relative_to(root).as_posix() for path in (root / SKILL).rglob("*") if path.is_file())
    return {**{name: f"{FOLDER}/{name}" for name in own}, **{path: path for path in skill}}


def metadata(root: Path = ROOT) -> dict:
    """The package's manifest, once it is fit to publish."""
    package = json.loads((root / FOLDER / "package.json").read_text())
    version = package.get("version", "")
    require(package.get("name") == PACKAGE, "wrong package name")
    require(re.fullmatch(npm.SEMVER, version) is not None, "the version must be a release SemVer")
    require("pi-package" in package.get("keywords", []), "Pi's gallery finds a package by its pi-package keyword")
    require(package.get("pi") == {"extensions": ["./extension.js"], "skills": ["./skills"], "image": PREVIEW, "video": FILM}, "Pi must load the extension and the skill, and its gallery show the picture and the film")
    dependencies = package.get("dependencies", {})
    require(set(dependencies) == {SERVER} and re.fullmatch(npm.SEMVER, dependencies[SERVER]) is not None, "the one dependency is the MCP server, pinned to an exact version")
    require("scripts" not in package, "the package runs no script on the machine that installs it")
    require(package.get("license") == "MIT", "wrong license")
    require((root / FOLDER / "LICENSE").read_bytes() == (root / "LICENSE").read_bytes(), "the license differs from the repository's")
    # npm refuses a trusted publication whose repository.url is not the repository of the workflow.
    require(package.get("repository") == {"type": "git", "url": f"git+https://github.com/{npm.REPOSITORY}.git", "directory": FOLDER}, "wrong source repository")
    require(package.get("publishConfig") == {"access": "public"}, "the package must be public, with provenance")
    # Pi shows the entries of CHANGELOG.md that are newer than the version it saw last.
    newest = re.search(r"^## (\S+)", (root / FOLDER / "CHANGELOG.md").read_text(), re.M)
    require(newest is not None and newest[1] == version, "the first entry of CHANGELOG.md must be this version")
    return package


def gate(ref: str, root: Path = ROOT) -> dict:
    package = metadata(root)
    if ref.startswith("refs/tags/"):
        require(ref == f"refs/tags/{TAG}{package['version']}", f"the tag must be {TAG}{package['version']}, the version of the package")
    return package


def protected_environment(get=npm.fetch) -> dict:
    return npm.protected_environment(get, ENVIRONMENT, f"{TAG}*")


def publishing_preflight(ref: str, event: str, mode: str, context: dict | None = None, get=npm.fetch) -> bool:
    gate(ref)
    requested = ref.startswith(f"refs/tags/{TAG}") and (event == "push" or (event == "workflow_dispatch" and mode == "publish"))
    if requested:
        npm.repository_context(context)
        protected_environment(get)
    return requested


def archive_info(archive: Path, root: Path = ROOT) -> dict:
    require(archive.is_absolute() and archive.is_file() and not archive.is_symlink() and archive.suffix == ".tgz", "archive must be an absolute regular .tgz file, not a link or directory")
    require(archive.stat().st_size <= npm.LIMIT, "archive is too large")
    package, expected, files = metadata(root), sources(root), {}
    require(archive.name == f"{PACKAGE.removeprefix('@').replace('/', '-')}-{package['version']}.tgz", f"{archive.name} is not the archive of this version")
    with tarfile.open(archive, "r:gz") as tar:
        for member in tar.getmembers():
            require(member.isfile() and not member.issym() and not member.islnk(), "archive contains a link or non-regular member")
            name = member.name.removeprefix("package/")
            require(member.name.startswith("package/") and name in expected and name not in files, f"archive has an unexpected or duplicate path: {member.name}")
            require(0 < member.size <= npm.LIMIT, f"{name} is empty or too large")
            require(member.mode == 0o644, f"unexpected mode for {name}")
            data = tar.extractfile(member).read(npm.LIMIT + 1)
            require(data == (root / expected[name]).read_bytes(), f"{name} is not the reviewed source bytes")
            files[name] = {"sha256": npm.sha(data), "bytes": len(data)}
    require(set(files) == set(expected), f"archive lacks {sorted(set(expected) - set(files))}")
    data = archive.read_bytes()
    source = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=root, text=True).strip()
    return {"schema": 1, "package": PACKAGE, "version": package["version"], "server": {"package": SERVER, "version": package["dependencies"][SERVER]}, "sourceRevision": source, "archiveSha256": npm.sha(data), "archiveIntegrity": npm.integrity(data), "files": files}


def inspect(archive: Path, receipt: Path, expected: str, record: Path | None = None) -> dict:
    require(re.fullmatch(r"[a-f0-9]{64}", expected) is not None, "expected receipt digest must be SHA256")
    require(npm.sha(receipt.read_bytes()) == expected, "producer receipt digest differs from the prerequisite output")
    measured = archive_info(archive)
    require(json.loads(receipt.read_text()) == measured, "archive, source or producer receipt changed after inspection")
    if record is not None:
        record.write_text(f"{measured['archiveSha256']}  {archive}\n")
    return measured


def stage(out: Path, root: Path = ROOT) -> None:
    """The package's folder, as npm packs it and as `pi install PATH` loads it once `npm install` ran there."""
    metadata(root)
    out.mkdir(parents=True, exist_ok=False)
    for name, path in sources(root).items():
        target = out / name
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes((root / path).read_bytes())


def pack(out: Path, github_output: Path | None) -> None:
    dirty = subprocess.check_output(["git", "status", "--porcelain", "--untracked-files=all", "--", FOLDER, SKILL], cwd=ROOT, text=True)
    require(not dirty.strip(), "commit the package and the skill before packing a release")
    out.mkdir(parents=True, exist_ok=False)
    with tempfile.TemporaryDirectory(prefix="qrscan-pi-pack-") as temporary:
        folder = Path(temporary) / "package"
        stage(folder)
        packed = json.loads(subprocess.check_output(["npm", "pack", "--ignore-scripts", "--json", "--pack-destination", str(out)], cwd=folder, env=npm.clean_npm_env(Path(temporary)), text=True, timeout=120))
    require(len(packed) == 1, "npm must pack exactly one package")
    archive = out / packed[0]["filename"]
    receipt = archive_info(archive)
    require(receipt["archiveIntegrity"] == packed[0]["integrity"], "npm integrity differs from inspected bytes")
    npm.write_json(out / "receipt.json", receipt)
    digest = npm.sha((out / "receipt.json").read_bytes())
    if github_output:
        with github_output.open("a") as handle:
            handle.write(f"receipt_sha256={digest}\n")
    print(json.dumps({"archive": str(archive), "receiptSha256": digest, "version": receipt["version"]}))


def consume(archive: Path, receipt: Path, expected: str, out: Path, registry: bool) -> None:
    """Install the package in a real Pi with `pi install npm:…` and read both codes of the sample in one session."""
    measured = inspect(archive, receipt, expected)
    out.mkdir(parents=True, exist_ok=False)
    source = ["--version", measured["version"]] if registry else ["--archive", str(archive)]
    with tempfile.TemporaryDirectory(prefix="qrscan-pi-consumer-") as temporary:
        subprocess.run(["node", str(ROOT / HOST), *source, "--out", str(out)], cwd=temporary, env=npm.clean_npm_env(Path(temporary)), check=True, timeout=900)
    result = json.loads((out / "pi-host.json").read_text())
    require(result.get("outcome") == "PASS" and result.get("installSource") == ("registry" if registry else "archive"), "Pi installed from another source")
    require((result.get("version"), result.get("integrity")) == (measured["version"], measured["archiveIntegrity"]), "Pi installed other bytes than the qualified archive")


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
    staging.add_argument("out", type=Path)
    packing = commands.add_parser("pack")
    packing.add_argument("--out", type=Path, required=True)
    packing.add_argument("--github-output", type=Path)
    inspecting = commands.add_parser("inspect")
    inspecting.add_argument("archive", type=Path)
    inspecting.add_argument("--strict", action="store_true", required=True)
    inspecting.add_argument("--receipt", type=Path, required=True)
    inspecting.add_argument("--expected-receipt", required=True)
    inspecting.add_argument("--record", type=Path)
    probe = commands.add_parser("registry")
    probe.add_argument("archive", type=Path)
    probe.add_argument("--out", type=Path, required=True)
    probe.add_argument("--uploaded", action="store_true")
    consumer = commands.add_parser("consume")
    consumer.add_argument("archive", type=Path)
    consumer.add_argument("--receipt", type=Path, required=True)
    consumer.add_argument("--expected-receipt", required=True)
    consumer.add_argument("--out", type=Path, required=True)
    consumer.add_argument("--registry", action="store_true")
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
        stage(args.out.resolve())
    elif args.command == "pack":
        pack(args.out.resolve(), args.github_output)
    elif args.command == "inspect":
        inspect(args.archive, args.receipt, args.expected_receipt, args.record)
    elif args.command == "registry":
        readback = npm.registry_after_upload if args.uploaded else npm.registry_probe
        print(readback(args.archive, args.out, info=archive_info))
    elif args.command == "consume":
        consume(args.archive, args.receipt, args.expected_receipt, args.out.resolve(), args.registry)


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, KeyError, json.JSONDecodeError, tarfile.TarError, subprocess.SubprocessError) as error:
        print(f"pi-release: {error}", file=sys.stderr)
        sys.exit(1)
