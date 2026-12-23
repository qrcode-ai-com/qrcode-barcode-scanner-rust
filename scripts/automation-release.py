#!/usr/bin/env python3
"""Build, inspect and read back the n8n, Node-RED and Activepieces packages; never build the scanner.

The three packages share one version, one tag (automation-vX.Y.Z) and one protected environment.
`pack` builds and tests each host's package once and records every archive. The later steps take
those archives: `consume` installs them in empty projects, `inspect` checks them again in the
publishing job, `registry` compares each one with what npm serves.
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
# The environment, registry and readback checks are the ones of the MCP adapter's release.
SPEC = importlib.util.spec_from_file_location("mcp_release", Path(__file__).with_name("mcp-release.py"))
npm = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(npm)
require = npm.require

ENVIRONMENT = "npm-automation"
TAG = "automation-v"
ENGINE = "@qrcode-ai-com/qrcode-barcode-scanner-wasm"
CORE = "integrations/automation-js-core"
CONSUMER = f"{CORE}/test/packed-consumers.mjs"
# npm runs these on the machine of whoever installs a package.
INSTALL_SCRIPTS = ("preinstall", "install", "postinstall", "prepare")
NODE = "dist/nodes/QrcodeBarcodeScanner/"
# The languages of the Node-RED editor. scan.html holds the English help, so en-US has labels only.
EDITOR_LANGUAGES = ("de", "es-ES", "fr", "ja", "ko", "pt-BR", "ru", "zh-CN", "zh-TW")
EDITOR_TEXTS = [f"nodes/locales/{name}" for name in ("en-US/scan.json", *(f"{language}/scan.{kind}" for language in EDITOR_LANGUAGES for kind in ("json", "html")))]
# The languages of Activepieces besides English.
BUILDER_TEXTS = [f"src/i18n/{language}.json" for language in ("ar", "de", "es", "fr", "ja", "nl", "pt", "zh", "zh-TW")]
# Every file of each archive. `source` files are the reviewed bytes at that path of the package's
# folder; `data` files are JSON the build writes again, equal to it once read; the build writes
# the others, and the receipt of the job that built them holds their sha256.
PACKAGES = {
    "n8n": {
        "name": "@qrcode-ai-com/n8n-nodes-qrcode-barcode-scanner",
        "source": {
            "LICENSE": "LICENSE", "README.md": "README.md", "package.json": "package.json",
            **{f"{NODE}{icon}": f"nodes/QrcodeBarcodeScanner/{icon}" for icon in ("qrcodeBarcodeScanner.svg", "qrcodeBarcodeScanner.dark.svg")},
        },
        "data": {
            "dist/package.json": "package.json",
            f"{NODE}QrcodeBarcodeScanner.node.json": "nodes/QrcodeBarcodeScanner/QrcodeBarcodeScanner.node.json",
        },
        "built": [f"{NODE}{stem}{suffix}" for stem in ("QrcodeBarcodeScanner.node", "scanCore") for suffix in (".js", ".js.map", ".d.ts")],
    },
    "node-red": {
        "name": "@qrcode-ai-com/node-red-qrcode-barcode-scanner",
        "source": {path: path for path in ("LICENSE", "README.md", "package.json", "nodes/scan.js", "nodes/scan.html", "nodes/scan-core.js", "examples/scan-image.json", *EDITOR_TEXTS)},
        "data": {},
        "built": [],
    },
    "activepieces": {
        "name": "@qrcode-ai-com/piece-qrcode-barcode-scanner",
        "source": {path: path for path in ("LICENSE", "README.md", *BUILDER_TEXTS)},
        "data": {},
        "built": ["package.json", "src/index.js", "THIRD-PARTY-NOTICES.txt"],
    },
}


def manifest(host: str, root: Path = ROOT) -> dict:
    return json.loads((root / "integrations" / host / "package.json").read_text())


def metadata(root: Path = ROOT) -> dict:
    """The version and the engine the three packages share, once each manifest is fit to publish."""
    versions, engines = set(), set()
    for host, spec in PACKAGES.items():
        package = manifest(host, root)
        version, engine = package.get("version", ""), package.get("dependencies", {}).get(ENGINE, "")
        require(package.get("name") == spec["name"], f"{host}: wrong package name")
        require(re.fullmatch(npm.SEMVER, version) is not None, f"{host}: the version must be a release SemVer")
        require(re.fullmatch(npm.SEMVER, engine) is not None, f"{host}: {ENGINE} must be pinned to an exact version")
        others = {"@activepieces/pieces-framework"} if host == "activepieces" else set()
        require(set(package["dependencies"]) == {ENGINE, *others}, f"{host}: the engine is the one runtime dependency")
        require(package.get("license") == "MIT", f"{host}: wrong license")
        require((root / "integrations" / host / "LICENSE").read_bytes() == (root / "LICENSE").read_bytes(), f"{host}: the license differs from the repository's")
        # npm refuses a trusted publication whose repository.url is not the repository of the workflow.
        require(package.get("repository") == {"type": "git", "url": f"git+https://github.com/{npm.REPOSITORY}.git", "directory": f"integrations/{host}"}, f"{host}: wrong source repository")
        require(package.get("publishConfig", {"access": "public"}) == {"access": "public"}, f"{host}: the package must be public, with provenance")
        require(not set(INSTALL_SCRIPTS) & set(package.get("scripts", {})), f"{host}: no script may run at installation")
        if host != "activepieces":
            lock = json.loads((root / "integrations" / host / "package-lock.json").read_text())
            for entry in (lock, lock["packages"][""]):
                require((entry.get("name"), entry.get("version")) == (spec["name"], version), f"{host}: package-lock.json names another version")
        versions.add(version)
        engines.add(engine)
    require(len(versions) == 1, f"the three packages must share one version, not {sorted(versions)}")
    require(len(engines) == 1, f"the three packages must share one engine, not {sorted(engines)}")
    return {"version": versions.pop(), "engine": engines.pop()}


def gate(ref: str, root: Path = ROOT) -> dict:
    shared = metadata(root)
    if ref.startswith("refs/tags/"):
        require(ref == f"refs/tags/{TAG}{shared['version']}", f"the tag must be {TAG}{shared['version']}, the version of the three packages")
    return shared


def protected_environment(get=npm.fetch) -> dict:
    return npm.protected_environment(get, ENVIRONMENT, f"{TAG}*")


def publishing_preflight(ref: str, event: str, mode: str, context: dict | None = None, get=npm.fetch) -> bool:
    gate(ref)
    requested = ref.startswith(f"refs/tags/{TAG}") and (event == "push" or (event == "workflow_dispatch" and mode == "publish"))
    if requested:
        npm.repository_context(context)
        protected_environment(get)
    return requested


def archive_name(host: str, version: str) -> str:
    return f"{PACKAGES[host]['name'].removeprefix('@').replace('/', '-')}-{version}.tgz"


def bundled_manifest(package: dict) -> dict:
    """The piece's published manifest, as integrations/activepieces/test/build.mjs writes it."""
    dropped = ("devDependencies", "peerDependencies", "scripts", "types", "bundleDeps", "bundleForkedEntries")
    return {**{key: value for key, value in package.items() if key not in dropped},
            "main": "./src/index.js",
            "dependencies": {ENGINE: package["dependencies"][ENGINE]},
            "files": ["src/index.js", "package.json", "src/i18n", "THIRD-PARTY-NOTICES.txt"]}


def archive_info(archive: Path, root: Path = ROOT) -> dict:
    require(archive.is_absolute() and archive.is_file() and not archive.is_symlink() and archive.suffix == ".tgz", "archive must be an absolute regular .tgz file, not a link or directory")
    require(archive.stat().st_size <= npm.LIMIT, "archive is too large")
    shared = metadata(root)
    hosts = {archive_name(host, shared["version"]): host for host in PACKAGES}
    require(archive.name in hosts, f"{archive.name} is not an archive of this version")
    host = hosts[archive.name]
    spec, folder = PACKAGES[host], root / "integrations" / host
    expected = {*spec["source"], *spec["data"], *spec["built"]}
    files = {}
    with tarfile.open(archive, "r:gz") as tar:
        for member in tar.getmembers():
            require(member.isfile() and not member.issym() and not member.islnk(), f"{host}: archive contains a link or non-regular member")
            name = member.name.removeprefix("package/")
            require(member.name.startswith("package/") and name in expected and name not in files, f"{host}: archive has an unexpected or duplicate path: {member.name}")
            require(0 < member.size <= npm.LIMIT, f"{host}: {name} is empty or too large")
            require(member.mode == 0o644, f"{host}: unexpected mode for {name}")
            data = tar.extractfile(member).read(npm.LIMIT + 1)
            if name in spec["source"]:
                require(data == (folder / spec["source"][name]).read_bytes(), f"{host}: {name} is not the reviewed source bytes")
            elif name in spec["data"]:
                require(json.loads(data) == json.loads((folder / spec["data"][name]).read_text()), f"{host}: {name} differs from the reviewed source")
            elif name == "package.json":
                require(json.loads(data) == bundled_manifest(manifest(host, root)), f"{host}: package.json is not the reviewed manifest as the bundler publishes it")
            files[name] = {"sha256": npm.sha(data), "bytes": len(data)}
    require(set(files) == expected, f"{host}: archive lacks {sorted(expected - set(files))}")
    data = archive.read_bytes()
    return {"host": host, "package": spec["name"], "version": shared["version"], "engine": shared["engine"], "archive": archive.name, "archiveSha256": npm.sha(data), "archiveIntegrity": npm.integrity(data), "files": files}


def release_info(archives: list[Path], root: Path = ROOT) -> dict:
    """What a release holds: exactly one archive per host, and the commit they come from."""
    packages = sorted((archive_info(archive, root) for archive in archives), key=lambda item: item["host"])
    require([item["host"] for item in packages] == sorted(PACKAGES), "a release is exactly one archive for each of the three hosts")
    source = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=root, text=True).strip()
    return {"schema": 1, **metadata(root), "sourceRevision": source, "packages": packages}


def inspect(archives: list[Path], receipt: Path, expected: str, record: Path | None = None) -> dict:
    require(re.fullmatch(r"[a-f0-9]{64}", expected) is not None, "expected receipt digest must be SHA256")
    require(npm.sha(receipt.read_bytes()) == expected, "producer receipt digest differs from the prerequisite output")
    measured = release_info(archives)
    require(json.loads(receipt.read_text()) == measured, "archives, source or producer receipt changed after inspection")
    if record is not None:
        digests = {item["archive"]: item["archiveSha256"] for item in measured["packages"]}
        record.write_text("".join(f"{digests[archive.name]}  {archive}\n" for archive in archives))
    return measured


def build(out: Path, environment: dict, work: Path) -> None:
    """Build, lint and test each host's package from its lockfile, then pack it once into OUT."""
    install = ["npm", "ci", "--ignore-scripts", "--no-audit", "--no-fund"]
    archive = ["npm", "pack", "--ignore-scripts", "--pack-destination", str(out)]
    piece, checkout = "integrations/activepieces/test", work / "activepieces"
    git = ["git", "-C", str(checkout)]

    def run(folder: str, *commands: list[str]) -> None:
        for command in commands:
            npm.progress(f"{folder}: {' '.join(command)}")
            subprocess.run(command, cwd=ROOT / folder, env=environment, check=True, timeout=900)

    run(CORE, install, ["node", "sync.mjs", "--check"], ["npm", "test"])
    run("integrations/n8n", install, ["npm", "run", "build"], ["npm", "run", "lint"], ["npm", "test"], archive)
    run("integrations/node-red", install, ["npm", "test"], archive)
    # The piece goes through the reproduced bundler first, then through Activepieces' own bundler and
    # framework source, from a sparse checkout at the revision stage.mjs pins: that archive is the one published.
    run(piece, install, ["npm", "test"])
    revision = subprocess.check_output(["node", "--input-type=module", "-e", "import { ACTIVEPIECES_REVISION } from '../stage.mjs'; console.log(ACTIVEPIECES_REVISION)"], cwd=ROOT / piece, env=environment, text=True).strip()
    require(re.fullmatch(r"[a-f0-9]{40}", revision) is not None, "stage.mjs must pin Activepieces to a commit")
    run(piece,
        ["git", "init", "-q", str(checkout)],
        [*git, "remote", "add", "origin", "https://github.com/activepieces/activepieces.git"],
        [*git, "sparse-checkout", "set", "packages/cli", "packages/pieces/framework", "packages/core/utils", "packages/core/piece-types"],
        [*git, "fetch", "-q", "--depth", "1", "--filter=blob:none", "origin", revision],
        [*git, "checkout", "-q", "FETCH_HEAD"],
        ["node", "build.mjs", "--activepieces", str(checkout)],
        ["npm", "run", "test:built"])
    name = archive_name("activepieces", manifest("activepieces")["version"])
    (out / name).write_bytes((ROOT / piece / "build" / name).read_bytes())


def pack(out: Path, github_output: Path | None) -> None:
    metadata()
    folders = [CORE, *(f"integrations/{host}" for host in PACKAGES)]
    dirty = subprocess.check_output(["git", "status", "--porcelain", "--untracked-files=all", "--", *folders], cwd=ROOT, text=True)
    require(not dirty.strip(), "commit the package files before packing a release")
    out.mkdir(parents=True, exist_ok=False)
    with tempfile.TemporaryDirectory(prefix="qrscan-automation-pack-") as temporary:
        environment = {key: value for key, value in npm.clean_npm_env(Path(temporary)).items() if not key.startswith("GIT_")}
        build(out, environment, Path(temporary))
    receipt = release_info(sorted(out.glob("*.tgz")))
    npm.write_json(out / "receipt.json", receipt)
    digest = npm.sha((out / "receipt.json").read_bytes())
    if github_output:
        with github_output.open("a") as handle:
            handle.write(f"receipt_sha256={digest}\n")
    print(json.dumps({"receiptSha256": digest, "version": receipt["version"], "archives": {item["archive"]: item["archiveSha256"] for item in receipt["packages"]}}, indent=2))


def consume(archives: list[Path], receipt: Path, expected: str, out: Path, registry: bool) -> None:
    """Install each package in its own empty project and read both codes of the sample through its host's entry point."""
    measured = inspect(archives, receipt, expected)
    out.mkdir(parents=True, exist_ok=False)
    paths = {archive.name: archive for archive in archives}
    with tempfile.TemporaryDirectory(prefix="qrscan-automation-consumer-") as temporary:
        command = ["node", str(ROOT / CONSUMER), "--out", str(out / "consumers.json")]
        for item in measured["packages"]:
            command += [f"--{item['host']}", str(paths[item["archive"]])]
        subprocess.run(command + (["--registry"] if registry else []), cwd=temporary, env=npm.clean_npm_env(Path(temporary)), check=True, timeout=900)
    result = json.loads((out / "consumers.json").read_text())
    require(result.get("installSource") == ("registry" if registry else "archive"), "the consumers installed from another source")
    installed = {item["host"]: (item["version"], item["integrity"]) for item in result["packages"]}
    require(installed == {item["host"]: (item["version"], item["archiveIntegrity"]) for item in measured["packages"]}, "the consumers installed other bytes than the qualified archives")


def registry(archive: Path, out: Path, uploaded: bool) -> str:
    out.mkdir(parents=True, exist_ok=True)
    answer = out / f"{archive.name.removesuffix('.tgz')}.json"
    if uploaded:
        return npm.registry_after_upload(archive, answer, info=archive_info)
    return npm.registry_probe(archive, answer, info=archive_info)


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
    packing = commands.add_parser("pack")
    packing.add_argument("--out", type=Path, required=True)
    packing.add_argument("--github-output", type=Path)
    inspecting = commands.add_parser("inspect")
    inspecting.add_argument("archives", type=Path, nargs="+")
    inspecting.add_argument("--strict", action="store_true", required=True)
    inspecting.add_argument("--receipt", type=Path, required=True)
    inspecting.add_argument("--expected-receipt", required=True)
    inspecting.add_argument("--record", type=Path)
    probe = commands.add_parser("registry")
    probe.add_argument("archive", type=Path)
    probe.add_argument("--out", type=Path, required=True)
    probe.add_argument("--uploaded", action="store_true")
    consumer = commands.add_parser("consume")
    consumer.add_argument("archives", type=Path, nargs="+")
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
    elif args.command == "pack":
        pack(args.out.resolve(), args.github_output)
    elif args.command == "inspect":
        inspect(args.archives, args.receipt, args.expected_receipt, args.record)
    elif args.command == "registry":
        print(registry(args.archive, args.out, args.uploaded))
    elif args.command == "consume":
        consume(args.archives, args.receipt, args.expected_receipt, args.out.resolve(), args.registry)


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, KeyError, json.JSONDecodeError, tarfile.TarError, subprocess.SubprocessError) as error:
        print(f"automation-release: {error}", file=sys.stderr)
        sys.exit(1)
