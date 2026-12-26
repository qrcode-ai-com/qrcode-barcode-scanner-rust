#!/usr/bin/env python3
"""Check the packaging recipes of qrscan against the public release, without building.

  check-packaging-recipes.py [--archive FILE] [--conda-schema FILE]
  check-packaging-recipes.py --self-test

The recipes under distribution/ (snap, alpine, msys2, macports, freebsd, nix, obs, ppa,
conda-forge, jsr) repack or rebuild the public release that distribution/releases/pins.toml
names. This check reads them as text and refuses:

  - another version, or a release URL that is not an asset of that tag of
    qrcode-ai-com/qrcode-barcode-scanner-rust;
  - a SHA-256 that the manifest of the release does not hold for that file;
  - a license field other than the channel's spelling of MIT AND Apache-2.0 AND ISC, any license field
    that names the AGPL, and a source build that leaves the GS1 NOTICE out;
  - panic=abort, a source build of more than the qrscan crate, or a source build that does not
    read the mixed fixture's QR code and Code 128 in the fast, frame and full profiles;
  - a glama.json or an artifacthub-repo.yml with a key its host does not define.

The Alpine recipe is a file under review at Alpine: it is judged against the release it names
itself. The Termux recipe is only read for panic=abort and for a build of more than the qrscan
crate: test-licensing.py checks its license, release-fanout.py its version and hash. The listings
of the 0.11.0 container image (artifacthub) and of the MCP server (glama) have their own versions.

With --archive (the downloaded release source archive) it also checks the archive's SHA-256, size
and SHA-512 (Alpine), that the files the recipes install and test exist in it, that its workspace
keeps the decoder's overflow checks (the rxing package up to 0.12.x, its qrcode-ai-rxing fork
after), and that the MacPorts and FreeBSD crate lists equal its Cargo.lock. YAML files are parsed
when PyYAML is installed, and the conda recipes are validated when --conda-schema names the recipe
JSON schema and jsonschema is installed; otherwise the check says what it skipped. Exit 0 when
every check passes, 1 when one fails, 2 for usage.
"""
import argparse
import hashlib
import io
import json
import pathlib
import re
import shutil
import sys
import tarfile
import tempfile
import tomllib

ROOT = pathlib.Path(__file__).resolve().parents[1]
PINS = "distribution/releases/pins.toml"
VERSION = tomllib.loads((ROOT / PINS).read_text(encoding="utf-8"))["engine"]["manifest"][1:-len(".json")]
MANIFEST = f"distribution/releases/v{VERSION}.json"
DOWNLOADS = "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/releases/download/"
LICENSE = "MIT AND Apache-2.0 AND ISC"
FIXTURE = "fixtures/symbology/mixed-code128-qr.png"
FIXTURE_SHA256 = "c636e8d56df483ff1ec06dbe9b5bcba226c579f8fc1c3d10c4ccf4e100762ec8"
PAYLOADS = ("https://qrc-ai.com/76xMa", "STOCK-4827")
# The smoke compares the "text" field of the JSON report, quoted for its shell or for Tcl.
TEXT_FIELD = re.compile(r'\\?"text\\?": \\?"')
# Digests that are not release assets, each named where it is pinned.
OTHER_DIGESTS = {
    FIXTURE_SHA256: "the mixed fixture",
    "d33f3c8d96a230358551e4fe707ea41aad4869cee6d139315e888daa455cda05": "the cgr.dev/chainguard/node:latest index",
    # The published container image 0.11.0 (distribution/artifacthub/compose-index.py checks them).
    "fd0433f29b0dabd469ce6a8fdcfc7bf6554960301b5bc57b5fca97928fd7cb96": "the image index of tag 0.11.0",
    "4dfcdfb66730e191176be72df398e0dadec15ed6dab25227149375fb3931f42c": "the amd64 image manifest",
    "8720bf185c698747893fbd67d33bda9f42ffa99ef86af094fbaa7e4a9298a359": "the arm64 image manifest",
    "6022934ca26dda33a52ea5f3d2585c0b7430a74e0c51cc9722aa1a4d8b711e64": "the amd64 image configuration",
    "2c1e8d30e960ecf1d32c88200b32dd3df38e80a379637ce2ac91c32d1cceea58": "the arm64 image configuration",
    "6963624a7b4f173e533e61f893cc67d3144bccd5be99ef5a93b5abcdfffeb366": "the listing index of tag 0.11.0-r1",
}
LICENSE_INSTALLED = ("LICENSE", "LICENSING.md", "crates/qrcode-ai-scanner/LICENSE-APACHE-2.0",
                     "crates/qrcode-ai-scanner/THIRD-PARTY.md", "crates/qrcode-ai-gs1/NOTICE")
NOTICE = "crates/qrcode-ai-gs1/NOTICE"

# Each recipe: its file, how it writes the version ({v}), its license line, whether it is a source
# build (then -p and the three-profile smoke are required) and where its smoke lives. The NOTICE is
# installed by the file itself unless `notice` names another one.
RECIPES = {
    "snap": {"file": "distribution/snap/snapcraft.yaml", "version": r"^version: '{v}'$",
             "license": r"^license: MIT AND Apache-2\.0 AND ISC$", "source_build": False, "notice": None},
    "alpine": {"file": "distribution/alpine/APKBUILD", "version": r"^pkgver={v}$",
               "license": r'^license="MIT AND Apache-2\.0"$', "source_build": True},
    "msys2": {"file": "distribution/msys2/mingw-w64-qrcode-barcode-scanner/PKGBUILD",
              "version": r"^pkgver={v}$", "license": r"^license=\('spdx:MIT AND Apache-2\.0 AND ISC'\)$",
              "source_build": True},
    "termux": {"file": "distribution/termux/qrcode-barcode-scanner/build.sh", "version": None,
               "license": None, "source_build": True, "smoke": None, "notice": None},
    "macports": {"file": "distribution/macports/graphics/qrcode-barcode-scanner/Portfile",
                 "version": r"^version\s+{v}$", "license": r"^license\s+MIT Apache-2 ISC$",
                 "source_build": True},
    "freebsd": {"file": "distribution/freebsd/graphics/qrcode-barcode-scanner/Makefile",
                "version": r"^DISTVERSION=\t{v}$", "license": r"^LICENSE=\tAPACHE20 ISCL MIT\nLICENSE_COMB=\tmulti$",
                "source_build": True},
    "nix": {"file": "distribution/nix/package.nix", "version": r'^  version = "{v}";$',
            "license": r"^    license = \[\n      lib\.licenses\.mit\n      lib\.licenses\.asl20\n      lib\.licenses\.isc\n    \];$",
            "source_build": True},
    "obs": {"file": "distribution/obs/qrcode-barcode-scanner.spec", "version": r"^Version:\s+{v}$",
            "license": r"^License:\s+MIT AND Apache-2\.0 AND ISC( AND [A-Za-z0-9.-]+)*$", "source_build": True},
    "ppa": {"file": "distribution/ppa/debian/rules", "version": None, "license": None,
            "source_build": True, "notice": "distribution/ppa/debian/docs"},
    "conda-cli": {"file": "distribution/conda-forge/recipes/qrcode-barcode-scanner-cli/recipe.yaml",
                  "version": r'^  version: "{v}"$', "license": r"^  license: MIT AND Apache-2\.0 AND ISC$",
                  "source_build": True,
                  "smoke": "distribution/conda-forge/recipes/qrcode-barcode-scanner-cli/test-scan.sh"},
    "conda-python": {"file": "distribution/conda-forge/recipes/qrcode-barcode-scanner/recipe.yaml",
                     "version": r'^  version: "{v}"$', "license": r"^  license: MIT AND Apache-2\.0 AND ISC$",
                     "source_build": False, "notice": None},
}
# The folders of the recipes that rebuild or repack the release, and the listings beside them.
RELEASE_CHANNELS = {"snap", "alpine", "msys2", "macports", "freebsd", "nix", "obs", "ppa", "conda-forge", "jsr"}
OTHER_CHANNELS = {"termux", "artifacthub", "glama"}
EXTRA_LICENSE_LINES = {
    "distribution/ppa/debian/copyright": r"^Files: \*\nCopyright: .+\nLicense: MIT and Apache-2\.0 and ISC$",
    "distribution/ppa/debian/changelog": r"^qrcode-barcode-scanner \({v}-1~ppa1~ubuntu24\.04\.1\) noble;",
    "distribution/artifacthub/compose-index.py": r'"io\.artifacthub\.package\.license": "AGPL-3\.0-or-later"',
    "distribution/jsr/stage-jsr-package.py": r'^LICENSE = "MIT AND Apache-2\.0 AND ISC"$',
}
# The releases up to 0.12 were under the AGPL. No recipe of a later release may say so.
AGPL_FIELD = re.compile(r"""(?im)^\s*(?:license|licenses?)\s*[=:(]?\s*['"(]*\s*(?:spdx:)?AGPL"""
                        r"""|lib\.licenses\.agpl|"license":\s*"AGPL""")
PANIC = re.compile(r"(?i)panic\s*=\s*['\"]?abort|PANIC=abort|-C\s*panic=abort")
HEX64 = re.compile(r"(?<![0-9a-f])[0-9a-f]{64}(?![0-9a-f])")
URL = re.compile(r"https://github\.com/qrcode-ai-com/qrcode-barcode-scanner(?:-rust)?/releases/download/[^\s\"')]+")
VERSION_SPELLINGS = ("${{ version }}", "${finalAttrs.version}", "${DISTVERSION}",
                     "${pkgver}", "$pkgver", "%{version}", "${version}", "$version")
ARCHIVE_SPELLINGS = ("${_archive}", "%{archive}", "${archive}", "$archive", "${distname}")
COMMENT = re.compile(r"^\s*(?:#|//|rem\s|;)")


class Report:
    def __init__(self):
        self.failures, self.passes, self.skipped = [], [], []

    def check(self, condition, success, failure):
        (self.passes if condition else self.failures).append(success if condition else failure)


def read(root, path):
    return (root / path).read_text(encoding="utf-8")


def spelled(pattern, version):
    return pattern.replace("{v}", re.escape(version))


def release_names(manifest):
    names = dict(manifest["release"]["assets"])
    names[manifest["release"]["checksums"]["name"]] = manifest["release"]["checksums"]
    return names


def manifest_digests(manifest):
    digests = {manifest["release"]["checksums"]["sha256"]: manifest["release"]["checksums"]["name"]}
    for name, asset in manifest["release"]["assets"].items():
        digests[asset["sha256"]] = name
        if "executable" in asset:
            digests[asset["executable"]["sha256"]] = f"{name}:{asset['executable']['path']}"
    for name, package in manifest["pypi"].items():
        digests |= {file["sha256"]: f"{name}:{path}" for path, file in package["files"].items()}
    wasm = manifest["npm"]["@qrcode-ai-com/qrcode-barcode-scanner-wasm"]
    digests |= {file["sha256"]: f"the npm WASM package:{path}" for path, file in wasm["files"].items()}
    return digests


def crate_checksums(text):
    """The crates.io packages of a Cargo.lock: {name-version: checksum}."""
    crates = {}
    for block in text.split("[[package]]")[1:]:
        fields = dict(re.findall(r'^(name|version|source|checksum) = "([^"]+)"$', block, re.M))
        if fields.get("source", "").startswith("registry+") and "checksum" in fields:
            crates[f"{fields['name']}-{fields['version']}"] = fields["checksum"]
    return crates


def check_recipes(root, archive=None, conda_schema=None):
    report = Report()
    manifest = json.loads(read(root, MANIFEST))
    assets = release_names(manifest)
    report.check(manifest["version"] == VERSION and manifest["tag"] == f"v{VERSION}",
                 f"the manifest is v{VERSION}", f"{MANIFEST} is {manifest.get('tag')}, not v{VERSION}")
    aport = re.search(r"^pkgver=(\S+)$", read(root, "distribution/alpine/APKBUILD"), re.M)
    aport = aport[1] if aport else VERSION
    versions = {"alpine": aport}
    alpine_manifest = root / f"distribution/releases/v{aport}.json"
    report.check(alpine_manifest.is_file(), f"alpine: names the public release {aport}",
                 f"alpine: distribution/releases has no manifest of {aport}")
    releases = {VERSION: manifest}
    if alpine_manifest.is_file():
        releases[aport] = json.loads(alpine_manifest.read_text(encoding="utf-8"))

    files = sorted(path for path in (root / "distribution").rglob("*") if path.is_file()
                   and path.relative_to(root).parts[1] in RELEASE_CHANNELS | OTHER_CHANNELS)
    for path in files:
        relative = path.relative_to(root).as_posix()
        channel = path.relative_to(root).parts[1]
        if path.suffix in (".png", ".wasm") or relative.endswith("package-lock.json"):
            continue
        text = path.read_text(encoding="utf-8")
        for number, line in enumerate(text.splitlines(), 1):
            # A README says in prose that panic=abort is never set; only recipe lines can set it.
            if path.suffix != ".md" and PANIC.search(line) and not COMMENT.match(line):
                report.failures.append(f"{relative}:{number} sets panic=abort")
        if channel in OTHER_CHANNELS:
            continue
        # The staging script of JSR carries an AGPL package as a refusal case of its self-test.
        if path.suffix != ".py" and AGPL_FIELD.search(text):
            report.failures.append(f"{relative} names the AGPL in a license field; the release is {LICENSE}")
        version = VERSION if path.suffix == ".md" else versions.get(channel, VERSION)
        release = releases.get(version, manifest)
        names, digests = release_names(release), manifest_digests(release)
        download = f"{DOWNLOADS}v{version}/"
        resolved = text
        for spelling in VERSION_SPELLINGS:
            resolved = resolved.replace(spelling, version)
        for spelling in ARCHIVE_SPELLINGS:
            resolved = resolved.replace(spelling, f"qrcode-barcode-scanner-cli-{version}-source")
        for match in URL.finditer(resolved):
            url = match[0]
            if url in (download, download.rstrip("/")):
                continue  # a base (master_sites, MASTER_SITES) the recipe appends an asset name to
            if not url.startswith(download):
                report.failures.append(f"{relative}: {url} is not a download of tag v{version} of the -rust repository")
                continue
            name = url[len(download):]
            if name not in names and "$" not in name:
                report.failures.append(f"{relative}: {name} is not an asset of v{version}")
        for match in HEX64.finditer(text):
            value = match[0]
            if value in digests or value in OTHER_DIGESTS:
                continue
            if relative.endswith(("Portfile", "distinfo")):
                continue  # crate checksums, checked against Cargo.lock below
            report.failures.append(f"{relative}: {value[:16]}… is not a digest of the v{version} manifest")

    for channel, recipe in RECIPES.items():
        path = root / recipe["file"]
        if not path.is_file():
            report.failures.append(f"{channel}: {recipe['file']} is missing")
            continue
        text = path.read_text(encoding="utf-8")
        version = versions.get(channel, VERSION)
        if recipe["version"]:
            report.check(re.search(spelled(recipe["version"], version), text, re.M), f"{channel}: version {version}",
                         f"{channel}: {recipe['file']} does not state version {version} as expected")
        if recipe["license"]:
            report.check(re.search(recipe["license"], text, re.M), f"{channel}: license {LICENSE}",
                         f"{channel}: {recipe['file']} does not state {LICENSE} in its license field")
        holder = recipe.get("notice", recipe["file"])
        if holder:
            report.check(NOTICE in read(root, holder), f"{channel}: installs the GS1 NOTICE",
                         f"{channel}: {holder} leaves {NOTICE} out")
        if recipe["source_build"]:
            narrow = re.search(r"-p qrcode-barcode-scanner-cli|--package[ =\"\n\t]+\"?qrcode-barcode-scanner-cli"
                               r"|--path crates/qrcode-ai-scanner-cli", text)
            report.check(narrow, f"{channel}: builds only the qrscan crate",
                         f"{channel}: {recipe['file']} does not limit the build to qrcode-barcode-scanner-cli")
            smoke_file = recipe.get("smoke", recipe["file"])
            if smoke_file:
                smoke = read(root, smoke_file)
                ok = (all(payload in smoke for payload in PAYLOADS) and TEXT_FIELD.search(smoke)
                      and re.search(r"fast[ ,]+frame[ ,]+full", smoke))
                report.check(ok, f"{channel}: reads both payloads in fast, frame and full",
                             f"{channel}: {smoke_file} does not check both payloads in the three profiles")
            else:
                report.skipped.append(f"{channel}: no smoke in the recipe (cross-compiled; run on the device)")
    for relative, pattern in EXTRA_LICENSE_LINES.items():
        pattern = spelled(pattern, VERSION)
        report.check(re.search(pattern, read(root, relative), re.M), f"{relative}: its license line or entry",
                     f"{relative} does not state what it must ({pattern})")

    snap = read(root, "distribution/snap/snapcraft.yaml")
    for target in ("x86_64-unknown-linux-gnu", "aarch64-unknown-linux-gnu"):
        asset = f"qrcode-barcode-scanner-cli-{VERSION}-{target}.tar.gz"
        data = assets[asset]
        report.check(data["sha256"] in snap and data["executable"]["sha256"] in snap,
                     f"snap: pins {asset} and its qrscan", f"snap: does not pin {asset} and its executable")
    source = f"qrcode-barcode-scanner-cli-{VERSION}-source.tar.gz"
    portfile = read(root, "distribution/macports/graphics/qrcode-barcode-scanner/Portfile")
    report.check(re.search(rf"^ +size +{assets[source]['size']}$", portfile, re.M), "macports: size of the archive",
                 "macports: checksums-append does not hold the archive's size")
    report.check(re.search(r"^conflicts\s+qrscan$", portfile, re.M), "macports: conflicts with the port qrscan",
                 "macports: the port qrscan also installs bin/qrscan; declare the conflict")
    distinfo = read(root, "distribution/freebsd/graphics/qrcode-barcode-scanner/distinfo")
    report.check(f"SIZE ({source}) = {assets[source]['size']}" in distinfo, "freebsd: size of the archive",
                 "freebsd: distinfo does not hold the archive's size")

    check_hosts(root, report)
    check_yaml(root, report, conda_schema)
    if archive:
        sha512 = read(root, "distribution/alpine/APKBUILD") if versions["alpine"] == VERSION else None
        check_archive(pathlib.Path(archive), assets[source], portfile, distinfo,
                      read(root, "distribution/freebsd/graphics/qrcode-barcode-scanner/Makefile.crates"), sha512, report)
    else:
        report.skipped.append("archive: no --archive, so hashes, files and crate lists were not compared with it")
    return report


def check_hosts(root, report):
    glama = json.loads(read(root, "distribution/glama/glama.json"))
    report.check(set(glama) <= {"$schema", "maintainers"} and glama.get("maintainers")
                 and len(set(glama["maintainers"])) == len(glama["maintainers"]),
                 "glama: glama.json has only $schema and distinct maintainers",
                 "glama: glama.json holds a key Glama's schema does not define, or no maintainer")
    package = json.loads(read(root, "distribution/glama/package.json"))
    report.check(package.get("dependencies") == {"@qrcode-ai-com/qrcode-barcode-scanner-mcp": "0.4.3"},
                 "glama: the container installs MCP 0.4.3 exactly", "glama: package.json does not pin MCP 0.4.3")
    repo = read(root, "distribution/artifacthub/artifacthub-repo.yml")
    keys = set(re.findall(r"^([A-Za-z]+):", repo, re.M))
    report.check(keys <= {"repositoryID", "owners", "ignore"} and "repositoryID" in keys,
                 "artifacthub: artifacthub-repo.yml has only Artifact Hub keys",
                 f"artifacthub: artifacthub-repo.yml has unknown keys {sorted(keys - {'repositoryID', 'owners', 'ignore'})}")
    index = (root / "distribution/artifacthub/published-index-0.11.0.json").read_bytes()
    report.check(hashlib.sha256(index).hexdigest() == "fd0433f29b0dabd469ce6a8fdcfc7bf6554960301b5bc57b5fca97928fd7cb96",
                 "artifacthub: the recorded index is the published one",
                 "artifacthub: published-index-0.11.0.json is not the published index")


def check_yaml(root, report, conda_schema):
    try:
        import yaml
    except ImportError:
        report.skipped.append("yaml: PyYAML is not installed, YAML files were read as text only")
        return
    snap = yaml.safe_load(read(root, "distribution/snap/snapcraft.yaml"))
    wanted = {"name": "qrcode-barcode-scanner", "base": "core24", "confinement": "strict", "grade": "stable",
              "license": LICENSE, "version": VERSION}
    report.check(all(snap.get(key) == value for key, value in wanted.items()), "snap: core24, strict, stable",
                 f"snap: {', '.join(f'{k}={snap.get(k)!r}' for k in wanted if snap.get(k) != wanted[k])}")
    report.check(set(snap.get("platforms", {})) == {"amd64", "arm64"}, "snap: platforms amd64 and arm64",
                 "snap: platforms are not amd64 and arm64")
    app = snap.get("apps", {}).get("qrscan", {})
    report.check(app.get("command") == "bin/qrscan-launcher" and set(app.get("plugs", [])) == {"home", "removable-media"},
                 "snap: the qrscan app runs the launcher with home and removable-media",
                 "snap: the qrscan app command or plugs differ")
    allowed_snap = {"name", "title", "version", "summary", "description", "license", "website", "source-code",
                    "issues", "contact", "base", "grade", "confinement", "platforms", "apps", "parts", "icon"}
    report.check(set(snap) <= allowed_snap, "snap: only known top-level keys",
                 f"snap: unknown top-level keys {sorted(set(snap) - allowed_snap)}")
    report.check(len(snap.get("summary", "")) <= 78, "snap: summary within 78 characters", "snap: summary too long")
    # The store takes a square PNG of at most 512 pixels; the size is in the first chunk of the file.
    icon = root / "distribution/snap" / str(snap.get("icon"))
    head = icon.read_bytes()[:24] if icon.is_file() else b""
    report.check(head[:8] == b"\x89PNG\r\n\x1a\n" and head[16:20] == head[20:24]
                 and int.from_bytes(head[16:20], "big") <= 512,
                 "snap: a square PNG icon within 512 pixels", "snap: the icon is not a square PNG within 512 pixels")
    recipes = {}
    for name in ("qrcode-barcode-scanner-cli", "qrcode-barcode-scanner"):
        recipes[name] = yaml.safe_load(read(root, f"distribution/conda-forge/recipes/{name}/recipe.yaml"))
        report.check(recipes[name]["package"]["name"] == name and recipes[name]["about"]["license"] == LICENSE,
                     f"conda {name}: name and license", f"conda {name}: name or license differ")
    repo = yaml.safe_load(read(root, "distribution/artifacthub/artifacthub-repo.yml"))
    owners = repo.get("owners", [])
    report.check(isinstance(owners, list) and all(set(owner) == {"name", "email"} for owner in owners),
                 "artifacthub: owners have a name and an email", "artifacthub: owners need name and email")
    if not conda_schema:
        report.skipped.append("conda: no --conda-schema, so the recipes were not validated against the format")
        return
    try:
        import jsonschema
    except ImportError:
        report.skipped.append("conda: jsonschema is not installed, the recipes were not validated")
        return
    schema = json.loads(pathlib.Path(conda_schema).read_text(encoding="utf-8"))
    for name, recipe in recipes.items():
        validator = jsonschema.validators.validator_for(schema)(schema)
        errors = sorted(validator.iter_errors(recipe), key=lambda error: list(error.path))
        report.check(not errors, f"conda {name}: valid against the recipe schema",
                     f"conda {name}: {'; '.join(error.message[:120] for error in errors[:3])}")


def check_archive(archive, asset, portfile, distinfo, freebsd_crates, apkbuild, report):
    data = archive.read_bytes()
    report.check(hashlib.sha256(data).hexdigest() == asset["sha256"] and len(data) == asset["size"],
                 "archive: SHA-256 and size of the manifest", "archive: not the published source archive")
    if apkbuild:
        report.check(hashlib.sha512(data).hexdigest() in apkbuild, "archive: SHA-512 (Alpine)",
                     "alpine: sha512sums does not hold the archive's SHA-512")
    else:
        report.skipped.append("alpine: its aport names another release, so its SHA-512 was not compared")
    top = f"qrcode-barcode-scanner-cli-{VERSION}-source/"
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as tar:
        names = set(tar.getnames())

        def member(path):
            return tar.extractfile(top + path).read()

        for path in (*LICENSE_INSTALLED, FIXTURE, "crates/qrcode-ai-scanner-cli/Cargo.toml", "Cargo.lock"):
            report.check(top + path in names, f"archive: holds {path}", f"archive: {path} is missing")
        report.check(hashlib.sha256(member(FIXTURE)).hexdigest() == FIXTURE_SHA256, "archive: the mixed fixture",
                     "archive: the mixed fixture differs")
        workspace = member("Cargo.toml").decode()
        # The decoder's table names its package: rxing up to 0.12.x, the qrcode-ai-rxing fork after,
        # so a recipe judges the archive of the release it names, whichever that is.
        report.check(re.search(r"\[profile\.release\.package\.(?:rxing|qrcode-ai-rxing)\]\s*\n"
                               r"overflow-checks = true", workspace)
                     and not PANIC.search(workspace), "archive: rxing overflow checks, no panic=abort",
                     "archive: the workspace release profile changed")
        lock = crate_checksums(member("Cargo.lock").decode())
    macports = {f"{name}-{version}": checksum for name, version, checksum in
                re.findall(r"^\s+([A-Za-z0-9_-]+)\s+(\d[^\s]*)\s+([0-9a-f]{64})", portfile, re.M)}
    report.check(macports == lock, f"macports: cargo.crates equals Cargo.lock ({len(lock)} crates)",
                 f"macports: cargo.crates differs from Cargo.lock ({len(set(macports) ^ set(lock))} entries)")
    listed = set(re.findall(r"([A-Za-z0-9_-]+-\d[^\s\\]*)", freebsd_crates.split("=", 1)[1]))
    distinfo_sums = dict(re.findall(r"^SHA256 \(rust/crates/(.+)\.crate\) = ([0-9a-f]{64})$", distinfo, re.M))
    report.check(listed == set(lock) and distinfo_sums == lock,
                 f"freebsd: Makefile.crates and distinfo equal Cargo.lock ({len(lock)} crates)",
                 "freebsd: Makefile.crates or distinfo differ from Cargo.lock")
    sizes = re.findall(r"^SIZE \(rust/crates/.+\.crate\) = \d+$", distinfo, re.M)
    report.check(len(sizes) == len(lock), "freebsd: a size for every crate", "freebsd: a crate size is missing")
    report.skipped.append("freebsd: crate sizes come from crates.io and are only re-read by `make makesum`")


def print_report(report):
    for line in report.passes:
        print(f"ok    {line}")
    for line in report.skipped:
        print(f"skip  {line}")
    for line in report.failures:
        print(f"FAIL  {line}", file=sys.stderr)
    print(f"packaging recipes: {len(report.passes)} passed, {len(report.skipped)} skipped, "
          f"{len(report.failures)} failed")


def self_test():
    """Copy the recipes, break each rule once and expect the check to say so."""
    problems = []
    digest = json.loads(read(ROOT, MANIFEST))["release"]["assets"][f"qrcode-barcode-scanner-cli-{VERSION}-source.tar.gz"]["sha256"]
    altered = digest[:-1] + ("0" if digest[-1] != "0" else "1")
    cases = [
        ("an AGPL license field", "distribution/msys2/mingw-w64-qrcode-barcode-scanner/PKGBUILD",
         "license=('spdx:MIT AND Apache-2.0 AND ISC')", "license=('spdx:AGPL-3.0-or-later')", "names the AGPL in a license field"),
        ("half of the license", "distribution/snap/snapcraft.yaml", "license: MIT AND Apache-2.0 AND ISC", "license: MIT",
         "does not state MIT AND Apache-2.0 AND ISC"),
        ("a build without the NOTICE", "distribution/obs/qrcode-barcode-scanner.spec",
         " crates/qrcode-ai-gs1/NOTICE", "", "leaves crates/qrcode-ai-gs1/NOTICE out"),
        ("another archive digest", "distribution/msys2/mingw-w64-qrcode-barcode-scanner/PKGBUILD",
         digest, altered, f"not a digest of the v{VERSION} manifest"),
        ("panic=abort", "distribution/obs/qrcode-barcode-scanner.spec", "%build\n",
         "%build\nexport CARGO_PROFILE_RELEASE_PANIC=abort\n", "sets panic=abort"),
        ("a whole-workspace build", "distribution/freebsd/graphics/qrcode-barcode-scanner/Makefile",
         "CARGO_BUILD_ARGS=\t--package qrcode-barcode-scanner-cli\nCARGO_TEST_ARGS=\t--package qrcode-barcode-scanner-cli\nCARGO_INSTALL_PATH=\tcrates/qrcode-ai-scanner-cli\n",
         "", "does not limit the build"),
        ("a smoke without the Code 128", "distribution/nix/package.nix", "STOCK-4827", "STOCK-0000",
         "does not check both payloads"),
        ("another release tag", "distribution/snap/snapcraft.yaml", f"releases/download/v{VERSION}",
         "releases/download/v0.10.0", f"is not a download of tag v{VERSION}"),
        ("another version", "distribution/msys2/mingw-w64-qrcode-barcode-scanner/PKGBUILD", f"pkgver={VERSION}\n",
         "pkgver=0.0.1\n", f"does not state version {VERSION}"),
        ("an aport of a release that does not exist", "distribution/alpine/APKBUILD", "pkgver=", "pkgver=9",
         "has no manifest of 9"),
        ("panic=abort in the Termux recipe", "distribution/termux/qrcode-barcode-scanner/build.sh",
         "termux_step_make() {\n", "termux_step_make() {\n\texport CARGO_PROFILE_RELEASE_PANIC=abort\n",
         "sets panic=abort"),
        ("a whole-workspace Termux build", "distribution/termux/qrcode-barcode-scanner/build.sh",
         "\t\t-p qrcode-barcode-scanner-cli\n", "\t\t--workspace\n", "does not limit the build"),
        ("a glama.json key Glama lacks", "distribution/glama/glama.json", '"maintainers"',
         '"name": "x", "maintainers"', "holds a key Glama's schema does not define"),
    ]
    with tempfile.TemporaryDirectory() as temporary:
        base = pathlib.Path(temporary) / "base"
        for part in ("distribution", "scripts"):
            shutil.copytree(ROOT / part, base / part, ignore=shutil.ignore_patterns("node_modules", "__pycache__"))
        clean = check_recipes(base)
        if clean.failures:
            problems.append(f"the recipes as they are fail: {clean.failures[:3]}")
        for name, path, old, new, needle in cases:
            box = pathlib.Path(temporary) / name.replace(" ", "-")
            shutil.copytree(base, box)
            text = (box / path).read_text()
            if old not in text:
                problems.append(f"{name}: the self-test cannot find {old!r} in {path}")
                continue
            (box / path).write_text(text.replace(old, new, 1))
            found = check_recipes(box).failures
            if not any(needle in failure for failure in found):
                problems.append(f"{name}: not refused ({found[:2]})")
    for problem in problems:
        print(f"SELF-TEST FAILED · {problem}", file=sys.stderr)
    print(f"self-test: {'FAILED' if problems else 'ok'} (the recipes as they are, {len(cases)} broken copies)")
    return 1 if problems else 0


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--archive", help="the downloaded source archive of the release")
    parser.add_argument("--conda-schema", help="the JSON schema of the conda recipe format")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    try:
        report = check_recipes(ROOT, args.archive, args.conda_schema)
    except (OSError, ValueError, KeyError) as error:
        print(f"check-packaging-recipes: {error}", file=sys.stderr)
        return 2
    print_report(report)
    return 1 if report.failures else 0


if __name__ == "__main__":
    sys.exit(main())
