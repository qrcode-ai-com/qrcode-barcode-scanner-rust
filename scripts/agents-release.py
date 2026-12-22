#!/usr/bin/env python3
"""Move the scanner engine that the MCP server, the agent skill and their bundles run on.

  agents-release.py engine X.Y.Z
  agents-release.py check
  agents-release.py --self-test

The MCP server (integrations/mcp), the skill (skills/qrcode-barcode-scanner), the agent plugin and
the OpenClaw bundle pin one published engine in their code, their tests and their pages. `engine`
moves all of them to a release that is public already: the seven npm packages of X.Y.Z must answer,
and the tag vX.Y.Z must be in this checkout (git fetch origin tag vX.Y.Z). It rewrites the version,
copies the report schema of that tag with its digest, and locks the integrity npm serves for each
package. It changes no version of the server, the skill or a bundle, commits nothing and publishes
nothing.

`check` proves that every file still names the one pinned engine and that the packaged schema is
the one of its digest. Stdlib only. Exit 0 when the step passes, 1 when it fails, 2 for usage.
"""
import argparse
import hashlib
import json
import pathlib
import re
import subprocess
import sys
import urllib.error
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parents[1]
ENGINE = "@qrcode-ai-com/qrcode-barcode-scanner"
TARGETS = ("darwin-arm64", "darwin-x64", "linux-arm64-gnu", "linux-x64-gnu", "linux-x64-musl", "win32-x64-msvc")
SERVER = "integrations/mcp"
SCHEMA = f"{SERVER}/scan-report.schema.json"
LOCK = f"{SERVER}/package-lock.json"
# Every file that names the pinned engine. In these files each mention of its version is the pin.
FILES = (
    ".github/workflows/ecosystem-checks.yml",
    "integrations/agent-plugin/README.md",
    f"{SERVER}/README.md",
    f"{SERVER}/package.json",
    f"{SERVER}/src/server.mjs",
    f"{SERVER}/test/packed-consumer.mjs",
    f"{SERVER}/test/protocol-consumer.mjs",
    f"{SERVER}/test/readme-consumer.mjs",
    "integrations/openclaw/README.md",
    "integrations/openclaw/scripts/build.mjs",
    "integrations/openclaw/scripts/setup.mjs",
    "scripts/mcp-release.py",
    "scripts/test-mcp-release.py",
    "skills/qrcode-barcode-scanner/README.md",
    "skills/qrcode-barcode-scanner/SKILL.md",
    "skills/qrcode-barcode-scanner/scripts/scan.mjs",
    "skills/qrcode-barcode-scanner/scripts/test.mjs",
)
# The two files that also hold the digest of the packaged schema; the first names the tag's commit.
DIGESTS = (f"{SERVER}/test/packed-consumer.mjs", "scripts/mcp-release.py")
VERSION = re.compile(r"\d+\.\d+\.\d+")


class Refused(Exception):
    """The pin cannot move, or the files do not agree on it."""


def pinned(root=ROOT):
    return json.loads((root / SERVER / "package.json").read_text(encoding="utf-8"))["dependencies"][ENGINE]


def moved(text, old, new):
    """TEXT with the exact version OLD replaced by NEW; 10.14.0 and 0.14.01 are other versions."""
    return re.sub(rf"(?<![\d.]){re.escape(old)}(?!\d|\.\d)", new, text)


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def public(version):
    """The seven npm manifests of the engine at VERSION, by package name."""
    manifests = {}
    for name in (ENGINE, *(f"{ENGINE}-{target}" for target in TARGETS)):
        try:
            with urllib.request.urlopen(f"https://registry.npmjs.org/{name}/{version}", timeout=30) as answer:
                manifests[name] = json.load(answer)
        except urllib.error.HTTPError as error:
            raise Refused(f"{name}@{version} is not on npm (HTTP {error.code}): publish the engine first") from error
        if manifests[name]["version"] != version:
            raise Refused(f"npm answered another version for {name}@{version}")
    return manifests


def locked(text, version, manifests):
    """The lockfile TEXT with the engine at VERSION. A package that asks for something else is refused."""
    lock = json.loads(text)
    lock["packages"][""]["dependencies"][ENGINE] = version
    for name, manifest in manifests.items():
        entry = lock["packages"][f"node_modules/{name}"]
        optional = {package: version for package in entry.get("optionalDependencies", {})}
        wanted = {"optionalDependencies": optional, **{key: entry.get(key) for key in ("os", "cpu", "libc", "engines", "dependencies")}}
        for key, value in wanted.items():
            if (manifest.get(key) or None) != (value or None):
                raise Refused(f"{name}@{version} changes {key}: write {LOCK} with npm and read the difference")
        entry.update(version=version, resolved=manifest["dist"]["tarball"], integrity=manifest["dist"]["integrity"])
        entry.update({"license": manifest["license"]} if "license" in entry else {})
        if optional:
            entry["optionalDependencies"] = optional
    return json.dumps(lock, indent=2, ensure_ascii=False) + "\n"


def of_tag(version, *arguments):
    done = subprocess.run(["git", "-C", str(ROOT), *arguments], capture_output=True)
    if done.returncode:
        raise Refused(f"the tag v{version} is not in this checkout: git fetch origin tag v{version}")
    return done.stdout


def move(version):
    old = pinned()
    check()
    lock = locked((ROOT / LOCK).read_text(encoding="utf-8"), version, public(version))
    schema = of_tag(version, "show", f"v{version}:spec/scan-report.schema.json")
    commit = of_tag(version, "rev-parse", f"v{version}^{{commit}}").decode()[:7]
    before = sha256((ROOT / SCHEMA).read_bytes())
    for path in FILES:
        file = ROOT / path
        text = moved(file.read_text(encoding="utf-8"), old, version)
        if path in DIGESTS:
            text = text.replace(before, sha256(schema))
            text = re.sub(rf"(Frozen v{re.escape(version)} )\([0-9a-f]{{7}}\)", rf"\1({commit})", text)
        file.write_text(text, encoding="utf-8")
    (ROOT / SCHEMA).write_bytes(schema)
    (ROOT / LOCK).write_text(lock, encoding="utf-8")
    check()
    return old


def check(root=ROOT):
    version = pinned(root)
    if not VERSION.fullmatch(version):
        raise Refused(f"{SERVER}/package.json pins {version!r}, not one exact version")
    silent = [path for path in FILES if moved((root / path).read_text(encoding="utf-8"), version, "") ==
              (root / path).read_text(encoding="utf-8")]
    if silent:
        raise Refused(f"no mention of engine {version} in {', '.join(silent)}")
    packages = json.loads((root / LOCK).read_text(encoding="utf-8"))["packages"]
    engines = {name: entry["version"] for name, entry in packages.items() if name.startswith(f"node_modules/{ENGINE}")}
    if len(engines) != 1 + len(TARGETS) or set(engines.values()) != {version}:
        raise Refused(f"{LOCK} does not lock the seven engine packages at {version}: {sorted(engines.items())}")
    digest = sha256((root / SCHEMA).read_bytes())
    for path in DIGESTS:
        if digest not in (root / path).read_text(encoding="utf-8"):
            raise Refused(f"{path} does not hold the digest of {SCHEMA}, {digest}")
    return version


def self_test():
    cases = (("engine 0.14.0, v0.14.0/", "engine 0.14.1, v0.14.1/"), ("scanner@0.14.0\n", "scanner@0.14.1\n"),
             ("moves to 0.14.0.", "moves to 0.14.1."), ("scanner-0.14.0.tgz", "scanner-0.14.1.tgz"),
             ("10.14.0 0.14.01 0.14.0.1", "10.14.0 0.14.01 0.14.0.1"))
    failures = [f"{text!r} became {moved(text, '0.14.0', '0.14.1')!r}" for text, wanted in cases
                if moved(text, "0.14.0", "0.14.1") != wanted]
    try:
        check()
    except Refused as error:
        failures.append(str(error))
    for failure in failures:
        print(f"SELF-TEST FAILED · {failure}", file=sys.stderr)
    print(f"self-test: {'FAILED' if failures else 'ok'} ({len(cases)} rewrites, {len(FILES)} files on one engine)")
    return 1 if failures else 0


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--self-test", action="store_true")
    commands = parser.add_subparsers(dest="command")
    commands.add_parser("engine", help="move every pin to a public engine release").add_argument("version")
    commands.add_parser("check", help="prove that every file names the same engine")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    try:
        if args.command == "engine":
            if not VERSION.fullmatch(args.version):
                parser.error("the version is X.Y.Z")
            old = move(args.version)
            print(f"moved {len(FILES)} files, the schema and the lockfile from engine {old} to {args.version}")
            print("Next: read the diff and \"From 0.3.7\" in integrations/mcp/README.md, then run"
                  " scripts/build-readme-actions.py and the checks of RELEASING.md.")
        elif args.command == "check":
            print(f"ok    {len(FILES)} files, the schema and the lockfile name engine {check()}")
        else:
            parser.print_usage(sys.stderr)
            return 2
    except Refused as error:
        print(f"agents-release: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
