#!/usr/bin/env python3
"""Move the versions that the MCP server, the agent skill and their bundles name.

  agents-release.py engine X.Y.Z
  agents-release.py skill X.Y.Z
  agents-release.py launch X.Y.Z
  agents-release.py check
  agents-release.py --self-test

The MCP server (integrations/mcp), the skill (skills/qrcode-barcode-scanner), the agent plugin and
the OpenClaw bundle pin a published engine in their code, their tests and their pages. `engine`
moves all of them to a release that is public already: the seven npm packages of X.Y.Z must answer,
and the tag vX.Y.Z must be in this checkout (git fetch origin tag vX.Y.Z). It rewrites the version,
copies the report schema of that tag with its digest, and locks the integrity npm serves for each
package. It changes no version of the server, the skill or a bundle, commits nothing and publishes
nothing.

`skill` moves the skill alone, for a skill that is released between two servers: its files with
the digests its helper checks, the job that runs that helper and the engine named in its row of the
agent plugin's page. The server keeps its engine. Such a skill cannot enter the OpenClaw bundle, whose setup installs one engine for both;
integrations/openclaw/scripts/build.mjs refuses it.

`launch` comes after the MCP server X.Y.Z is on npm, and before anything that starts it is published:
the reviewed launch of every page and install button, the job that proves that launch, the pins of
the MCP Registry listing, the MCP Bundle and the Glama package. It reads the commit of the tag
agents-vX.Y.Z, the engine that tag pins and the integrity npm serves, and refuses a server npm does
not hold. Dated records of what is public (README.md, RELEASING.md, distribution/README.md) stay
for the person who publishes.

`check` proves that every file names the engine of the server, or of the skill for the skill's files,
and that the packaged schema is the one of its digest. Stdlib only. Exit 0 when the step passes, 1 when it fails, 2 for usage.
"""
import argparse
import base64
import datetime
import hashlib
import io
import json
import pathlib
import re
import subprocess
import sys
import tarfile
import urllib.error
import urllib.parse
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parents[1]
ENGINE = "@qrcode-ai-com/qrcode-barcode-scanner"
TARGETS = ("darwin-arm64", "darwin-x64", "linux-arm64-gnu", "linux-x64-gnu", "linux-x64-musl", "win32-x64-msvc")
SERVER = "integrations/mcp"
SCHEMA = f"{SERVER}/scan-report.schema.json"
LOCK = f"{SERVER}/package-lock.json"
SKILL = "skills/qrcode-barcode-scanner"
# Every file that names the engine of the server. In these files each mention of its version is the pin.
FILES = (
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
)
# Every file that names the engine of the skill. SKILL.md holds the pin, in its front matter.
SKILL_FILES = (
    ".github/workflows/ecosystem-checks.yml",
    f"{SKILL}/README.md",
    f"{SKILL}/SKILL.md",
    f"{SKILL}/references/report.md",
    f"{SKILL}/scripts/scan.mjs",
    "integrations/agent-plugin/claude-directory/README.md",
    "integrations/agent-plugin/claude-directory/skills/qrcode-barcode-scanner/SKILL.md",
    "integrations/agent-plugin/hermes/README.md",
)
# The plugin's page names both engines: the server's in its table, the skill's in this command.
PLUGIN_PAGE = "integrations/agent-plugin/README.md"
SKILL_INSTALL = f"--save-exact {ENGINE}@%s\n"
# The helper loads these files of the engine, and only with the digests it holds.
HELPER = f"{SKILL}/scripts/scan.mjs"
HELPER_FILES = {"index.js": ENGINE, "native.js": ENGINE,
                **{f"qrcode-barcode-scanner.{target}.node": f"{ENGINE}-{target}" for target in TARGETS}}
# The two files that also hold the digest of the packaged schema; the first names the tag's commit.
DIGESTS = (f"{SERVER}/test/packed-consumer.mjs", "scripts/mcp-release.py")
VERSION = re.compile(r"\d+\.\d+\.\d+")
ADAPTER = f"{ENGINE}-mcp"
RAW = "https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust"
REGISTRY_PINS = "scripts/mcp-registry-publish.py"
BUNDLE_PINS = "scripts/build-mcpb-bundle.py"
ACCEPTANCE = ".github/workflows/destination-acceptance.yml"
# Every file that names the published server; the two lockfiles hold its whole dependency graph.
LAUNCH_LOCKS = ("distribution/glama/package-lock.json", "distribution/mcpb/package-lock.json")
LAUNCH_FILES = (
    ".github/workflows/integration-glama.yml",
    ".github/workflows/mcpb.yml",
    "distribution/glama/Dockerfile",
    "distribution/glama/README.md",
    "distribution/glama/package.json",
    "distribution/mcpb/README.md",
    "distribution/mcpb/check/consumer.mjs",
    "distribution/mcpb/check/package-lock.json",
    "distribution/mcpb/check/package.json",
    "distribution/mcpb/manifest.json",
    "distribution/mcpb/package.json",
    "distribution/readme-actions.json",
    *(f"integrations/agent-plugin/{name}" for name in (
        ".antigravity-plugin/README.md", ".mcp.json", "README.md", "gemini-extension.json", "goose/qrscan-extension.yaml",
        "junie/qrcode-barcode-scanner/mcp/.mcp.json", "kimi.plugin.json", "mcp.json", "mcp_config.json",
        "opencode/plugin.mjs", "pi/extension.js")),
    BUNDLE_PINS,
    "scripts/check-packaging-recipes.py",
    REGISTRY_PINS,
    "scripts/stage-glama-package.py",
)
# Lines about older releases: their versions are history, not the pin.
HISTORY = ("fixture of tags v0.11.0", "The engine from 0.13.0 holds")


class Refused(Exception):
    """The pin cannot move, or the files do not agree on it."""


def pinned(root=ROOT):
    return json.loads((root / SERVER / "package.json").read_text(encoding="utf-8"))["dependencies"][ENGINE]


def skill_pinned(root=ROOT):
    found = re.findall(rf'^  engine: "{re.escape(ENGINE)}@([^"]+)"$', (root / SKILL / "SKILL.md").read_text(encoding="utf-8"), re.M)
    if len(found) != 1 or not VERSION.fullmatch(found[0]):
        raise Refused(f"{SKILL}/SKILL.md does not pin one exact engine: {found}")
    return found[0]


def moved(text, old, new):
    """TEXT with the exact version OLD replaced by NEW; 10.14.0 and 0.14.01 are other versions. The
    digit before a version in the address of an install link is the end of an encoded @, `%40`."""
    return re.sub(rf"(?:(?<![\d.])|(?<=%40)){re.escape(old)}(?!\d|\.\d)", new, text)


def moved_links(text, old, new):
    """TEXT with the server OLD replaced by NEW inside the base64 configuration of its Cursor links."""
    def link(found):
        config = urllib.parse.unquote(found[0]).rstrip("=")
        config = base64.b64decode(config + "=" * (-len(config) % 4)).decode("utf-8")
        encoded = base64.b64encode(moved(config, old, new).encode()).decode()
        return urllib.parse.quote(encoded, safe="+/") if found[0].endswith("%3D") else encoded if found[0].endswith("=") else encoded.rstrip("=")
    return re.sub(r"(?<=config=)eyJ[A-Za-z0-9+/]+(?:%3D|=)*", link, text)


def installed(text, package):
    """The versions of PACKAGE that the commands, configurations and links of TEXT install."""
    return set(re.findall(rf"(?<![\w/-]){re.escape(package)}@(\d+\.\d+\.\d+)", text + urllib.parse.unquote(text)))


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


def helper_digests(text):
    """The digests that the helper's TEXT holds, by file name."""
    return dict(re.findall(r'^  "([\w.-]+)": "([0-9a-f]{64})",$', text, re.M))


def published_digests(manifests):
    """The digest of each file the helper loads, read from the archives npm serves for MANIFESTS."""
    archives = {}
    for name in set(HELPER_FILES.values()):
        dist = manifests[name]["dist"]
        data = fetched(dist["tarball"])
        if "sha512-" + base64.b64encode(hashlib.sha512(data).digest()).decode() != dist["integrity"]:
            raise Refused(f"the archive of {name} is not the one npm describes")
        archives[name] = tarfile.open(fileobj=io.BytesIO(data), mode="r:gz")
    return {file: sha256(archives[name].extractfile(f"package/{file}").read()) for file, name in HELPER_FILES.items()}


def skill_files(version, manifests):
    """Write the engine VERSION in every place that names the skill's, and the digests of its files in the helper."""
    old = skill_pinned()
    for path in SKILL_FILES:
        file = ROOT / path
        file.write_text(moved(file.read_text(encoding="utf-8"), old, version), encoding="utf-8")
    helper = ROOT / HELPER
    text = helper.read_text(encoding="utf-8")
    before, after = helper_digests(text), published_digests(manifests)
    for name, digest in after.items():
        text = text.replace(f'"{name}": "{before[name]}"', f'"{name}": "{digest}"')
    helper.write_text(text, encoding="utf-8")
    page = ROOT / PLUGIN_PAGE
    page.write_text(page.read_text(encoding="utf-8").replace(SKILL_INSTALL % old, SKILL_INSTALL % version), encoding="utf-8")


def move_skill(version):
    old = skill_pinned()
    check()
    manifests = public(version)
    of_tag(version, "rev-parse", f"v{version}^{{commit}}")
    skill_files(version, manifests)
    check()
    return old


def move(version):
    old = pinned()
    check()
    behind = skill_pinned() != version
    manifests = public(version)
    lock = locked((ROOT / LOCK).read_text(encoding="utf-8"), version, manifests)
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
    if behind:
        skill_files(version, manifests)
    check()
    return old


def constant(path, name):
    """The string that the Python file PATH assigns to NAME."""
    found = re.findall(rf'^{name} = "([^"]+)"', (ROOT / path).read_text(encoding="utf-8"), re.M)
    if len(found) != 1:
        raise Refused(f"{path} does not assign {name} once")
    return found[0]


def fetched(url):
    with urllib.request.urlopen(url, timeout=30) as answer:
        return answer.read()


def integrity(data):
    return "sha256-" + sha256(data)


def launch_lock(text, version, manifest, source):
    """The lockfile TEXT of a package that installs the server: its graph is SOURCE's, the tag's own lock."""
    lock = json.loads(text)
    lock["version"] = lock["packages"][""]["version"] = version
    lock["packages"][""]["dependencies"] = {ADAPTER: version}
    graph = {**manifest["dependencies"]}
    for name, entry in lock["packages"].items():
        if name == f"node_modules/{ADAPTER}":
            entry.update(version=version, resolved=manifest["dist"]["tarball"], integrity=manifest["dist"]["integrity"],
                         dependencies=dict(sorted(manifest["dependencies"].items())), engines=manifest["engines"])
        elif name:
            if name not in source or source[name].get("dev"):
                raise Refused(f"the server {version} no longer installs {name}: write the lockfile with npm")
            graph.update({**source[name].get("dependencies", {}), **source[name].get("optionalDependencies", {})})
            lock["packages"][name] = source[name]
    missing = sorted(name for name in graph if f"node_modules/{name}" not in lock["packages"])
    if missing:
        raise Refused(f"the server {version} also installs {', '.join(missing)}: write the lockfile with npm")
    return json.dumps(lock, indent=2, ensure_ascii=False) + "\n"


def launch(version):
    old, old_engine = constant(REGISTRY_PINS, "VERSION"), constant(BUNDLE_PINS, "ENGINE_VERSION")
    tag = f"agents-v{version}"

    def at_tag(path):
        done = subprocess.run(["git", "-C", str(ROOT), "show", f"{tag}:{path}"], capture_output=True)
        if done.returncode:
            raise Refused(f"the tag {tag} is not in this checkout: git fetch origin tag {tag}")
        return done.stdout

    package = json.loads(at_tag(f"{SERVER}/package.json"))
    if package["version"] != version:
        raise Refused(f"the tag {tag} holds the server {package['version']}")
    engine = package["dependencies"][ENGINE]
    try:
        manifest = json.loads(fetched(f"https://registry.npmjs.org/{ADAPTER}/{version}"))
    except urllib.error.HTTPError as error:
        raise Refused(f"{ADAPTER}@{version} is not on npm (HTTP {error.code}): publish it first") from error
    if manifest["dependencies"] != package["dependencies"]:
        raise Refused(f"npm serves {ADAPTER}@{version} with other dependencies than the tag {tag}")
    source = json.loads(at_tag(LOCK))["packages"]
    engine_commit = of_tag(engine, "rev-parse", f"v{engine}^{{commit}}").decode().strip()
    commit = subprocess.run(["git", "-C", str(ROOT), "rev-parse", f"{tag}^{{commit}}"], capture_output=True, check=True,
                            text=True).stdout.strip()
    # The values that are neither version: the old one, then the one it becomes.
    values = {
        constant(REGISTRY_PINS, "SOURCE_COMMIT"): commit,
        constant(REGISTRY_PINS, "SERVER_SHA256"): sha256(at_tag(f"{SERVER}/server.json")),
        constant(REGISTRY_PINS, "NPM_INTEGRITY"): manifest["dist"]["integrity"],
        constant(BUNDLE_PINS, "ENGINE_COMMIT"): engine_commit,
    }
    for notice in ("THIRD-PARTY.md", "LICENSE-APACHE-2.0"):
        path = f"crates/qrcode-ai-scanner/{notice}"
        values[integrity(of_tag(old_engine, "show", f"v{old_engine}:{path}"))] = integrity(of_tag(engine, "show", f"v{engine}:{path}"))
    bundle = (ROOT / BUNDLE_PINS).read_text(encoding="utf-8")
    absent = [value for value in values if value.startswith("sha256-") and value not in bundle]
    if absent:
        raise Refused(f"{BUNDLE_PINS} pins other notices than those of v{old_engine}")
    written = {path: launch_lock((ROOT / path).read_text(encoding="utf-8"), version, manifest, source) for path in LAUNCH_LOCKS}
    for path in LAUNCH_FILES:
        lines = (ROOT / path).read_text(encoding="utf-8").split("\n")
        lines = [line if any(mark in line for mark in HISTORY) else moved(moved(line, old, version), old_engine, engine) for line in lines]
        text = moved_links("\n".join(lines), old, version)
        for before, after in values.items():
            text = text.replace(before, after)
        written[path] = text
    text = (ROOT / ACCEPTANCE).read_text(encoding="utf-8")
    for name, value in (("ADAPTER_VERSION", version), ("ADAPTER_ENGINE", engine)):
        text, count = re.subn(rf"(?m)^( +{name}: )\S+$", rf"\g<1>{value}", text)
        if count != 1:
            raise Refused(f"{ACCEPTANCE} does not set {name} once")
    written[ACCEPTANCE] = text
    today = datetime.datetime.now(datetime.timezone.utc).date().isoformat()
    reviewed = "distribution/readme-actions.json"
    written[reviewed] = re.sub(r'("reviewedOn": ")[^"]+', rf"\g<1>{today}", written[reviewed])
    for path, text in written.items():
        (ROOT / path).write_text(text, encoding="utf-8")
    return old, old_engine, engine, len(written)


def check(root=ROOT):
    version = pinned(root)
    if not VERSION.fullmatch(version):
        raise Refused(f"{SERVER}/package.json pins {version!r}, not one exact version")
    skill = skill_pinned(root)
    for engine, paths in ((version, FILES), (skill, SKILL_FILES)):
        silent = [path for path in paths if moved((root / path).read_text(encoding="utf-8"), engine, "") ==
                  (root / path).read_text(encoding="utf-8")]
        if silent:
            raise Refused(f"no mention of engine {engine} in {', '.join(silent)}")
        for path in paths:
            # One right mention is not enough: a command left behind still installs the older engine.
            wanted = {engine, skill} if path == PLUGIN_PAGE else {engine}
            behind = installed((root / path).read_text(encoding="utf-8"), ENGINE) - wanted
            if behind:
                raise Refused(f"{path} still installs the engine {', '.join(sorted(behind))}, not {engine}")
    if SKILL_INSTALL % skill not in (root / PLUGIN_PAGE).read_text(encoding="utf-8"):
        raise Refused(f"{PLUGIN_PAGE} does not install the skill's engine {skill}")
    held = helper_digests((root / HELPER).read_text(encoding="utf-8"))
    if set(held) != set(HELPER_FILES):
        raise Refused(f"{HELPER} holds the digests of {sorted(held)}, not of {sorted(HELPER_FILES)}")
    packages = json.loads((root / LOCK).read_text(encoding="utf-8"))["packages"]
    engines = {name: entry["version"] for name, entry in packages.items() if name.startswith(f"node_modules/{ENGINE}")}
    if len(engines) != 1 + len(TARGETS) or set(engines.values()) != {version}:
        raise Refused(f"{LOCK} does not lock the seven engine packages at {version}: {sorted(engines.items())}")
    digest = sha256((root / SCHEMA).read_bytes())
    for path in DIGESTS:
        if digest not in (root / path).read_text(encoding="utf-8"):
            raise Refused(f"{path} does not hold the digest of {SCHEMA}, {digest}")
    return version, skill


def self_test():
    cases = (("engine 0.14.0, v0.14.0/", "engine 0.14.1, v0.14.1/"), ("scanner@0.14.0\n", "scanner@0.14.1\n"),
             ("moves to 0.14.0.", "moves to 0.14.1."), ("scanner-0.14.0.tgz", "scanner-0.14.1.tgz"),
             ("&arg=mcp%400.14.0&id=", "&arg=mcp%400.14.1&id="),
             ("10.14.0 0.14.01 0.14.0.1 400.14.0", "10.14.0 0.14.01 0.14.0.1 400.14.0"))
    failures = [f"{text!r} became {moved(text, '0.14.0', '0.14.1')!r}" for text, wanted in cases
                if moved(text, "0.14.0", "0.14.1") != wanted]
    try:
        check()
    except Refused as error:
        failures.append(str(error))
    page = f"npm install {ENGINE}@0.14.1\nnpx {ADAPTER}@0.4.1\n@{ENGINE}@9.9.9 {ENGINE}-wasm@0.1.0 {ENGINE}@latest"
    if installed(page, ENGINE) != {"0.14.1", "9.9.9"} or installed(page, ADAPTER) != {"0.4.1"}:
        failures.append(f"installed read {installed(page, ENGINE)} and {installed(page, ADAPTER)}")
    if installed(f"goose://extension?arg={urllib.parse.quote(ADAPTER, safe='')}%400.4.0&id=qrscan", ADAPTER) != {"0.4.0"}:
        failures.append("installed does not read the server of a goose link")
    link = lambda server: "?config=" + urllib.parse.quote(base64.b64encode(f'{{"args":["mcp@{server}"]}}'.encode()).decode(), safe="+/") + ")"
    if moved_links(link("0.4.0"), "0.4.0", "0.4.1") != link("0.4.1") or moved_links(link("0.4.0"), "0.3.9", "0.4.1") != link("0.4.0"):
        failures.append("moved_links does not move the server of a Cursor link")
    # The lockfile of a package that installs the server: rebuilt from the tag's graph, or refused.
    server = f"node_modules/{ADAPTER}"
    lock = json.dumps({"version": "0.3.7", "packages": {
        "": {"version": "0.3.7"}, server: {"license": "MIT"}, "node_modules/zod": {"version": "4.0.0"}}})
    manifest = {"dependencies": {"zod": "4.1.0"}, "engines": {"node": ">=22"},
                "dist": {"tarball": "file.tgz", "integrity": "sha512-A"}}
    packages = json.loads(launch_lock(lock, "0.3.8", manifest, {"node_modules/zod": {"version": "4.1.0"}}))["packages"]
    wanted = {"": {"version": "0.3.8", "dependencies": {ADAPTER: "0.3.8"}}, "node_modules/zod": {"version": "4.1.0"},
              server: {"license": "MIT", "version": "0.3.8", "resolved": "file.tgz", "integrity": "sha512-A",
                       "dependencies": manifest["dependencies"], "engines": manifest["engines"]}}
    if packages != wanted:
        failures.append(f"launch_lock wrote {packages}")
    for label, source, named in (
            ("gone", {}, "no longer installs"), ("dev only", {"node_modules/zod": {"dev": True}}, "no longer installs"),
            ("new", {"node_modules/zod": {"dependencies": {"extra": "1.0.0"}}}, "also installs extra")):
        try:
            launch_lock(lock, "0.3.8", manifest, source)
            failures.append(f"launch_lock accepted a graph whose package is {label}")
        except Refused as error:
            if named not in str(error):
                failures.append(f"launch_lock refused a {label} package with {error}")
    try:
        listed = constant(REGISTRY_PINS, "VERSION")
        absent = [path for path in (*LAUNCH_FILES, *LAUNCH_LOCKS, ACCEPTANCE)
                  if listed not in (ROOT / path).read_text(encoding="utf-8")]
        if absent:
            failures.append(f"these files do not name the listed server: {', '.join(absent)}")
        for path in LAUNCH_FILES:
            behind = installed((ROOT / path).read_text(encoding="utf-8"), ADAPTER) - {listed}
            if behind:
                failures.append(f"{path} still starts the server {', '.join(sorted(behind))}, not {listed}")
    except Refused as error:
        failures.append(str(error))
    for failure in failures:
        print(f"SELF-TEST FAILED · {failure}", file=sys.stderr)
    print(f"self-test: {'FAILED' if failures else 'ok'} ({len(cases)} rewrites, {len(FILES)} files on the server's engine, {len(SKILL_FILES)} on the skill's)")
    return 1 if failures else 0


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--self-test", action="store_true")
    commands = parser.add_subparsers(dest="command")
    commands.add_parser("engine", help="move every pin to a public engine release").add_argument("version")
    commands.add_parser("skill", help="move the skill alone to a public engine release").add_argument("version")
    commands.add_parser("launch", help="name a server that npm serves in every launch and pin").add_argument("version")
    commands.add_parser("check", help="prove that every file names its pinned engine")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    try:
        if args.command in ("engine", "skill", "launch") and not VERSION.fullmatch(args.version):
            parser.error("the version is X.Y.Z")
        if args.command == "launch":
            old, old_engine, engine, count = launch(args.version)
            print(f"moved {count} files from the server {old} on {old_engine} to {args.version} on {engine}")
            print("Next: run scripts/build-readme-actions.py, read the diff, then the checks of RELEASING.md.")
        elif args.command == "engine":
            old = move(args.version)
            print(f"moved {len(FILES)} files, the schema and the lockfile from engine {old} to {args.version}, and the skill with them")
            print("Next: read the diff and \"From 0.3.7\" in integrations/mcp/README.md, then run"
                  " scripts/build-readme-actions.py and the checks of RELEASING.md.")
        elif args.command == "skill":
            old = move_skill(args.version)
            print(f"moved the {len(SKILL_FILES)} files of the skill from engine {old} to {args.version}")
            print("Next: raise the version in its SKILL.md and README.md, update its row in integrations/agent-plugin/README.md,"
                  " run scripts/build-readme-actions.py and \"A skill between two adapters\" of RELEASING.md.")
        elif args.command == "check":
            server, skill = check()
            print(f"ok    {len(FILES)} files, the schema and the lockfile name engine {server}; the {len(SKILL_FILES)} files of the skill name {skill}")
        else:
            parser.print_usage(sys.stderr)
            return 2
    except Refused as error:
        print(f"agents-release: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
