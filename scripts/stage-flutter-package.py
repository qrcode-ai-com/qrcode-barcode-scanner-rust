#!/usr/bin/env python3
"""Stage a portable Flutter package from this candidate's normalized .crate files.

Python >= 3.11, stdlib only. Packing uses cargo package --locked --no-verify;
it does not compile. --core-archive and --gs1-archive accept already packed
candidates. --extract safely unpacks the immutable stage in downstream CI jobs;
--sha256 is the digest the job that packed it gave as an output, and another
archive is refused before anything is written.

The core is vendored under rust/vendor/ and the binding's scanner-core path
points there. When the candidate has the GS1 crate, the core's packed manifest
names it by version alone, so its .crate is vendored beside the core and the
staged binding manifest patches crates.io to it: the dependency stays the path
package the committed binding lockfile records.
"""

import argparse
import gzip
import hashlib
import io
import json
import os
import pathlib
import re
import subprocess
import sys
import tarfile
import tempfile
import tomllib
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
CORE = "crates/qrcode-ai-scanner"
GS1 = "crates/qrcode-ai-gs1"
GS1_PACKAGE = "qrcode-ai-gs1"
BINDING = "bindings/flutter"
VENDOR = "rust/vendor/qrcode-barcode-scanner"
GS1_VENDOR = "rust/vendor/qrcode-ai-gs1"
METADATA = "flutter-bundle"
MAX_ARCHIVE_BYTES = 256 * 1024 * 1024
PUBIGNORE_CORE = b"\n!rust/vendor/qrcode-barcode-scanner/.cargo_vcs_info.json\n"
PUBIGNORE_GS1 = b"!rust/vendor/qrcode-ai-gs1/.cargo_vcs_info.json\n"
# What the staged binding manifest gains when the GS1 crate is vendored: the core's dependency
# on it, by version only once packed, resolves to the vendored copy.
GS1_PATCH = {"crates-io": {GS1_PACKAGE: {"path": "vendor/qrcode-ai-gs1"}}}
DEPENDENCY_KINDS = ("dependencies", "dev-dependencies", "build-dependencies")
TARGET_KINDS = {"lib": ("autolib", "src"), "bin": ("autobins", "src/bin"),
                "example": ("autoexamples", "examples"), "test": ("autotests", "tests"),
                "bench": ("autobenches", "benches")}
# The pubspec's pub.dev screenshots live here; every download of the package
# carries them, so a file here that the pubspec does not declare is refused.
SCREENSHOTS = "doc/screenshots"
# pub.dev's screenshot rules (dart.dev/tools/pub/pubspec#screenshots, checked
# by pana when pub.dev analyzes the upload): at most 10, a description of 1 to
# 160 characters, a path inside the package without a colon, at most 4 MiB,
# a PNG, JPEG, GIF or WebP image.
MAX_SCREENSHOTS = 10
MAX_SCREENSHOT_DESCRIPTION = 160
MAX_SCREENSHOT_BYTES = 4 * 1024 * 1024
SCREENSHOT_SIGNATURES = {".png": (b"\x89PNG\r\n\x1a\n",), ".jpg": (b"\xff\xd8\xff",), ".jpeg": (b"\xff\xd8\xff",),
                         ".gif": (b"GIF87a", b"GIF89a"), ".webp": (b"RIFF",)}
# The native folders of the Flutter plugin templates, one a platform.
PLATFORM_FOLDERS = ("android", "darwin", "ios", "linux", "macos", "web", "windows")
# pub.dev learns a package's licenses from one file: pana, its analyzer, reads the root file named
# exactly LICENSE, finds each license text in it, and finds none when more than half of its tokens,
# or 50 in a row, belong to no license. The package is MIT AND Apache-2.0 AND ISC, so its LICENSE is
# the root MIT text, the Apache-2.0 text of the core (the bytes the package also carries as
# LICENSE-APACHE-2.0) and the ISC text of quirc, as the core's THIRD-PARTY.md quotes it, with one
# blank line between two texts. The separator holds no word, so pana counts no token in it.
# Every other package keeps the MIT text alone.
FLUTTER_LICENSE_SEPARATOR = b"\n"


def require(condition, message):
    if not condition:
        raise ValueError(message)


def isc_text(notices):
    """quirc's license, its name and copyright first, from the one block of THIRD-PARTY.md that quotes it."""
    quoted = [block for block in re.findall(rb"^```text\n(.*?)^```$", notices, re.M | re.S)
              if block.startswith(b"quirc -- ")]
    require(len(quoted) == 1, f"{CORE}/THIRD-PARTY.md quotes quirc's license {len(quoted)} times, not once")
    return quoted[0]


def flutter_license(*texts):
    """The Flutter package's LICENSE: the MIT text, the Apache-2.0 text and the ISC text, with
    FLUTTER_LICENSE_SEPARATOR between two."""
    return FLUTTER_LICENSE_SEPARATOR.join(texts)


def binding_license(snapshot):
    """The LICENSE the candidate's binding must hold: flutter_license of the root LICENSE, the core's
    LICENSE-APACHE-2.0 and the ISC text of the core's THIRD-PARTY.md."""
    sources = {name: snapshot.get(f"{CORE}/{name}") for name in ("LICENSE-APACHE-2.0", "THIRD-PARTY.md")}
    for name, data in sources.items():
        require(data is not None, f"the candidate has no {CORE}/{name}")
    return flutter_license(snapshot["LICENSE"], sources["LICENSE-APACHE-2.0"], isc_text(sources["THIRD-PARTY.md"]))


def validate_binding_license(data, snapshot):
    require(data == binding_license(snapshot),
            f"binding LICENSE mismatch: not the root LICENSE, {CORE}/LICENSE-APACHE-2.0, then the ISC text of "
            f"{CORE}/THIRD-PARTY.md, with {FLUTTER_LICENSE_SEPARATOR!r} between two")


def safe_name(name):
    parts = name.split("/")
    require(bool(name) and all(part not in ("", ".", "..") for part in parts)
            and not re.search(r"[\\:\x00-\x1f\x7f]", name), f"unsafe path: {name!r}")
    return name


def read_archive(data):
    """Read a single tar stream, refusing aliases, links and hidden members."""
    if data[:2] == b"\x1f\x8b":
        with gzip.GzipFile(fileobj=io.BytesIO(data)) as zipped:
            data = zipped.read(MAX_ARCHIVE_BYTES + 1)
    require(len(data) <= MAX_ARCHIVE_BYTES, "archive exceeds size limit")
    files, names, folded = {}, set(), set()
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:") as archive:
        members = archive.getmembers()
        for member in members:
            name = safe_name(member.name)
            require(name not in names and name.casefold() not in folded, f"duplicate path: {name}")
            names.add(name)
            folded.add(name.casefold())
            require(member.isfile() or member.isdir(), f"non-regular archive member: {name}")
            if member.isfile():
                files[name] = archive.extractfile(member).read()
        if members:
            last = members[-1]
            end = last.offset_data + last.size + (-last.size % 512)
            require(not any(data[end:]), "nonzero data after archive end")
    require(files, "empty archive")
    for name in names:
        require(not any(str(parent) in files for parent in pathlib.PurePosixPath(name).parents),
                f"file/directory collision: {name}")
    return files


def digest(files):
    """SHA-256 of sorted UTF-8 paths and bytes, both length-prefixed."""
    result = hashlib.sha256()
    for name, data in sorted(files.items()):
        for part in (name.encode(), data):
            result.update(len(part).to_bytes(8, "big"))
            result.update(part)
    return result.hexdigest()


def archive_bytes(files):
    stream = io.BytesIO()
    with tarfile.open(fileobj=stream, mode="w", format=tarfile.PAX_FORMAT) as archive:
        for name, data in sorted(files.items()):
            member = tarfile.TarInfo(safe_name(name))
            member.size = len(data)
            member.mode = 0o755 if name.endswith(".sh") else 0o644
            archive.addfile(member, io.BytesIO(data))
    compressed = io.BytesIO()
    with gzip.GzipFile(
        fileobj=compressed, mode="wb", compresslevel=9, filename="", mtime=0
    ) as zipped:
        zipped.write(stream.getvalue())
    return compressed.getvalue()


def write_tree(root, files):
    require(not root.exists(), f"output already exists: {root}")
    root.mkdir(parents=True)
    for name, data in sorted(files.items()):
        path = root / safe_name(name)
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
        path.chmod(0o755 if name.endswith(".sh") else 0o644)


def read_tree(root):
    files = {}
    for path in sorted(root.rglob("*")):
        require(not path.is_symlink(), f"symlink in staged tree: {path}")
        if path.is_file():
            require(path.stat().st_nlink == 1, f"hard link in staged tree: {path}")
            files[safe_name(path.relative_to(root).as_posix())] = path.read_bytes()
        else:
            require(path.is_dir(), f"non-regular staged file: {path}")
    return files


def extract(archive, sha256, output):
    """Unpack ARCHIVE into OUTPUT, when it is the one whose digest the job that packed it gave."""
    require(re.fullmatch(r"[0-9a-f]{64}", sha256), f"--sha256 is not 64 hexadecimal characters: {sha256!r}")
    data = archive.read_bytes()
    found = hashlib.sha256(data).hexdigest()
    require(found == sha256, f"{archive} is not the archive the stage job packed: sha256 {found}, not {sha256}")
    write_tree(output, read_archive(data))


def subfiles(files, prefix):
    return {name[len(prefix) + 1:]: data for name, data in files.items() if name.startswith(prefix + "/")}


def path_dependencies(manifest):
    """Visit normal, dev, build, target, workspace and patch dependency tables."""
    for key, value in manifest.items():
        if key in ("dependencies", "dev-dependencies", "build-dependencies", "replace"):
            for name, dependency in value.items():
                if isinstance(dependency, dict) and "path" in dependency:
                    yield name, dependency["path"]
        elif key == "patch":
            for dependencies in value.values():
                yield from path_dependencies({"dependencies": dependencies})
        elif key in ("workspace", "target"):
            if key == "workspace":
                yield from path_dependencies(value)
            else:
                for target in value.values():
                    yield from path_dependencies(target)


def validate_paths(files):
    for name, data in files.items():
        if pathlib.PurePosixPath(name).name != "Cargo.toml":
            continue
        manifest = tomllib.loads(data.decode())
        for dependency, relative in path_dependencies(manifest):
            require(isinstance(relative, str) and relative and not re.search(r"[\\:\x00-\x1f]", relative)
                    and not relative.startswith("/"), f"invalid path dependency: {name}: {dependency}")
            parts = list(pathlib.PurePosixPath(name).parent.parts)
            for part in relative.split("/"):
                if part == "..":
                    require(parts, f"escaping path dependency: {name}: {dependency}")
                    parts.pop()
                elif part not in ("", "."):
                    parts.append(part)
            target = "/".join([*parts, "Cargo.toml"])
            require(target in files, f"missing path dependency: {name}: {dependency} -> {target}")


def yaml_scalar(text):
    """A one-line YAML scalar: plain, 'single' or "double" quoted; anything else is refused."""
    if text.startswith("'"):
        require(len(text) > 1 and text.endswith("'") and "'" not in text[1:-1].replace("''", ""),
                f"unreadable scalar: {text}")
        return text[1:-1].replace("''", "'")
    if text.startswith('"'):
        value = json.loads(text)
        require(isinstance(value, str), f"unreadable scalar: {text}")
        return value
    require(not re.match(r"[-?:,\[\]{}#&*!|>%@`]", text) and ": " not in text and " #" not in text
            and not text.endswith(":"), f"unreadable scalar: {text}")
    return text


def pubspec_screenshots(text):
    """The pubspec's screenshots as (description, path) pairs, in order.

    Reads the one block form this package writes: a top-level `screenshots:`
    followed by entries of `  - description: TEXT` and `    path: PATH`, each
    value a one-line scalar. Any other shape is refused rather than guessed.
    """
    lines = text.splitlines()
    heads = [index for index, line in enumerate(lines) if re.match(r"screenshots\s*:", line)]
    if not heads:
        return []
    require(len(heads) == 1 and re.fullmatch(r"screenshots:\s*", lines[heads[0]]),
            "pubspec screenshots: one block list expected")
    entries = []
    for line in lines[heads[0] + 1:]:
        if not line.strip() or re.match(r"\s*#", line):
            continue
        if not line[0].isspace():
            break
        found = re.fullmatch(r"  (- |  )(description|path): (\S.*?)\s*", line)
        require(found, f"pubspec screenshots: unreadable line {line.strip()!r}")
        start, key, value = found.groups()
        if start == "- ":
            entries.append({})
        require(entries and key not in entries[-1], f"pubspec screenshots: misplaced {key}")
        entries[-1][key] = yaml_scalar(value)
    require(entries, "pubspec screenshots: empty list")
    require(all(set(entry) == {"description", "path"} for entry in entries),
            "pubspec screenshots: each entry needs a description and a path")
    return [(entry["description"], entry["path"]) for entry in entries]


def screenshot_problems(pubspec, files):
    """Each way the PUBSPEC text's screenshots break pub.dev's rules, judged
    against FILES (path -> bytes): the package's files, or those pub publishes.
    A file under SCREENSHOTS that no entry declares is a problem too."""
    try:
        entries = pubspec_screenshots(pubspec)
    except ValueError as error:
        return [str(error)]
    problems = []
    if len(entries) > MAX_SCREENSHOTS:
        problems.append(f"{len(entries)} screenshots, pub.dev shows at most {MAX_SCREENSHOTS}")
    paths = [path for _, path in entries]
    problems += [f"{path}: declared twice" for path in sorted({path for path in paths if paths.count(path) > 1})]
    for description, path in entries:
        if not 0 < len(description) <= MAX_SCREENSHOT_DESCRIPTION:
            problems.append(f"{path}: a description of {len(description)} characters, "
                            f"not 1 to {MAX_SCREENSHOT_DESCRIPTION}")
        try:
            safe_name(path)
        except ValueError:
            problems.append(f"{path}: not a relative path inside the package without a colon")
            continue
        suffix = pathlib.PurePosixPath(path).suffix.lower()
        if suffix not in SCREENSHOT_SIGNATURES:
            problems.append(f"{path}: not a PNG, JPEG, GIF or WebP file name")
            continue
        data = files.get(path)
        if data is None:
            problems.append(f"{path}: not in the package's files")
            continue
        if len(data) > MAX_SCREENSHOT_BYTES:
            problems.append(f"{path}: {len(data)} bytes, above pub.dev's {MAX_SCREENSHOT_BYTES}")
        if not (data.startswith(SCREENSHOT_SIGNATURES[suffix]) and (suffix != ".webp" or data[8:12] == b"WEBP")):
            problems.append(f"{path}: its bytes are not a {suffix[1:].upper()} image")
    problems += [f"{name}: a screenshot the pubspec does not declare"
                 for name in sorted(files) if name.startswith(SCREENSHOTS + "/") and name not in paths]
    return problems


def pubspec_platforms(text):
    """The platforms the pubspec's `flutter: plugin: platforms:` block declares, in order."""
    found = re.search(r"(?m)^flutter:\n(?:[ #].*\n|\n)*?  plugin:\n    platforms:\n((?: {6}.*(?:\n|\Z)|\n)*)", text)
    return re.findall(r"(?m)^ {6}([a-z]+):", found.group(1)) if found else []


def template_problems(pubspec, files):
    """What `flutter create --template=plugin_ffi` left in FILES that no declared platform uses: a
    native folder of another platform, the shared C folder src/, or the sample function sum()."""
    declared = pubspec_platforms(pubspec)
    folders = {name.split("/")[0] for name in files if "/" in name}
    problems = [f"{folder}/: the pubspec declares no {folder} platform"
                for folder in PLATFORM_FOLDERS if folder in folders and folder not in declared]
    if "src" in folders:
        problems.append("src/: the C sources of the template; the native code is rust/")
    problems += [f"{platform}: declared, without a {platform}/ folder" for platform in declared
                 if platform not in folders]
    problems += [f"{name}: the sample function of the template" for name, data in sorted(files.items())
                 if name.endswith((".c", ".cc", ".cpp", ".h", ".m", ".mm", ".swift")) and b"sum_long_running" in data]
    return problems


def normalized_dependencies(tables, workspace):
    result = {}
    for kind in DEPENDENCY_KINDS:
        expected = {}
        for name, dependency in tables.get(kind, {}).items():
            dependency = {"version": dependency} if isinstance(dependency, str) else dict(dependency)
            if dependency.pop("workspace", False):
                inherited = workspace["dependencies"][name]
                inherited = {"version": inherited} if isinstance(inherited, str) else dict(inherited)
                if "features" in inherited and "features" in dependency:
                    dependency["features"] = inherited["features"] + dependency["features"]
                dependency = inherited | dependency
            require("registry" not in dependency, "normalized core named registry needs explicit index validation")
            if kind == "dev-dependencies" and "version" not in dependency:
                continue
            for key in ("path", "base", "git", "branch", "tag", "rev"):
                dependency.pop(key, None)
            expected[name] = dependency
        if expected:
            result[kind] = expected
    return result


def resolved_targets(manifest, package, source):
    """Resolve the candidate's declared and Cargo-inferred compilation targets."""
    result = {}
    for kind, (auto, directory) in TARGET_KINDS.items():
        inferred = {}
        if kind == "lib":
            name = package["name"].replace("-", "_")
            if "src/lib.rs" in source:
                inferred[name] = "src/lib.rs"
            declared = [dict(manifest[kind])] if kind in manifest else []
            for target in declared:
                target.setdefault("name", name)
                target.setdefault("path", "src/lib.rs")
        else:
            for path in subfiles(source, directory):
                parts = path.split("/")
                if not parts[0].startswith("."):
                    if len(parts) == 1 and path.endswith(".rs"):
                        inferred[path[:-3]] = f"{directory}/{path}"
                    elif len(parts) == 2 and parts[1] == "main.rs":
                        inferred[parts[0]] = f"{directory}/{path}"
            if kind == "bin" and "src/main.rs" in source:
                inferred[package["name"]] = "src/main.rs"
            declared = [dict(target) for target in manifest.get(kind, [])]
            for target in declared:
                if "path" not in target:
                    require(target.get("name") in inferred, f"normalized core {kind} target cannot be inferred")
                    target["path"] = inferred[target["name"]]
        names = [target["name"] for target in declared]
        require(len(names) == len(set(names)), f"normalized core duplicate {kind} targets")
        autodiscover = package.get(auto, kind not in manifest or package.get("edition", "2015") != "2015")
        if kind == "lib":
            autodiscover = package.get(auto, True) and not declared
        if autodiscover:
            paths = {target["path"] for target in declared}
            declared += [{"name": name, "path": path} for name, path in inferred.items()
                         if name not in names and path not in paths]
        if declared:
            result[kind] = sorted(declared, key=lambda target: target["name"])
    return result


def normalized_lints(tables):
    """Resolve Cargo's default table-form lint priority without dropping fields."""
    result = {}
    for tool, lints in tables.items():
        require(isinstance(lints, dict), f"normalized core invalid lint table: {tool}")
        result[tool] = {}
        for name, lint in lints.items():
            if isinstance(lint, dict):
                lint = {"priority": 0} | lint
                require(type(lint["priority"]) is int, f"normalized core invalid lint priority: {tool}.{name}")
            result[tool][name] = lint
    return result


def validate_normalized_manifest(manifest, original, workspace, source):
    """Allow Cargo's inheritance and target expansion, not new manifest semantics."""
    package = manifest["package"]
    expected_package = {key: workspace["package"][key] if isinstance(value, dict) and value.get("workspace") else value
                        for key, value in original["package"].items()}
    require("workspace" not in manifest and "workspace" not in package, "core archive still inherits a workspace")
    auto_fields = {auto for auto, directory in TARGET_KINDS.values()}
    generated = {
        "build": "build.rs" if "build.rs" in source else False,
        "readme": next((name for name in ("README.md", "README.txt", "README") if name in source), False),
        "resolver": workspace.get("resolver", {"2024": "3", "2021": "2"}.get(expected_package.get("edition"), "1")),
    }
    for key in set(expected_package) | set(package):
        if key in auto_fields:
            require(package.get(key, expected_package.get(key)) in (False, expected_package.get(key)),
                    f"normalized core package mismatch: {key}")
        else:
            require(key in expected_package or key in generated, f"normalized core unexpected package key: {key}")
            expected = expected_package.get(key, generated.get(key))
            if key in ("build", "readme") and expected is True:
                expected = "build.rs" if key == "build" else "README.md"
            require(package.get(key) == expected, f"normalized core package mismatch: {key}")
    expected_dependencies = normalized_dependencies(original, workspace)
    for kind in DEPENDENCY_KINDS:
        require(manifest.get(kind, {}) == expected_dependencies.get(kind, {}), f"normalized core {kind} mismatch")
    expected_platforms = {platform: normalized_dependencies(tables, workspace)
                          for platform, tables in original.get("target", {}).items()}
    require(manifest.get("target", {}) == expected_platforms, "normalized core target dependencies mismatch")
    expected_targets = resolved_targets(original, expected_package, source)
    actual_targets = resolved_targets(manifest, package, source)
    require(actual_targets == expected_targets, "normalized core compilation targets mismatch")
    for targets in actual_targets.values():
        for target in targets:
            require(safe_name(target["path"]) in source, f"normalized core target missing: {target['path']}")
    compared = {"package", "target", *DEPENDENCY_KINDS, *TARGET_KINDS}
    expected_other = {key: value for key, value in original.items() if key not in compared | {"patch", "replace"}}
    if expected_other.get("lints", {}).get("workspace"):
        expected_other["lints"] = workspace.get("lints", {})
    actual_other = {key: value for key, value in manifest.items() if key not in compared}
    for remaining in (expected_other, actual_other):
        if "lints" in remaining:
            remaining["lints"] = normalized_lints(remaining["lints"])
    require(actual_other == expected_other, "normalized core remaining manifest fields mismatch")


def validate_crate(files, source, workspace, revision, license_bytes, *, package, directory, label):
    """A packed crate is the candidate's DIRECTORY, normalized by Cargo and nothing else."""
    manifest = tomllib.loads(files["Cargo.toml"].decode())
    original = tomllib.loads(source["Cargo.toml"].decode())
    validate_normalized_manifest(manifest, original, workspace, source)
    require(manifest["package"]["name"] == package, f"wrong {label} package")
    require(files["LICENSE"] == license_bytes, f"{label} LICENSE mismatch")
    require(files["Cargo.toml.orig"] == source["Cargo.toml"], f"{label} source manifest mismatch")
    vcs = json.loads(files[".cargo_vcs_info.json"])
    require(vcs.get("git", {}).get("sha1") == revision and not vcs["git"].get("dirty")
            and vcs.get("path_in_vcs") == directory, f"{label} candidate/source revision mismatch")
    generated = {"Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json"}
    require(set(files) - generated == set(source) - {"Cargo.toml"}, f"{label} source file set mismatch")
    for name, data in source.items():
        if name != "Cargo.toml":
            require(files[name] == data, f"{label} source bytes mismatch: {name}")
    validate_paths(files)


def validate_core(files, source, workspace, revision, license_bytes):
    validate_crate(files, source, workspace, revision, license_bytes,
                   package="qrcode-barcode-scanner", directory=CORE, label="core")


def validate_gs1(files, source, workspace, revision, license_bytes):
    validate_crate(files, source, workspace, revision, license_bytes,
                   package=GS1_PACKAGE, directory=GS1, label="GS1 crate")


def has_gs1(snapshot):
    """Whether the candidate holds the GS1 crate the core depends on."""
    return any(name.startswith(GS1 + "/") for name in snapshot)


def unpack(archive, prefix, label):
    packed = read_archive(archive)
    require(all(name.startswith(prefix + "/") for name in packed), f"{label} archive name/version mismatch")
    return subfiles(packed, prefix)


def bundle(core_archive, snapshot, revision, gs1_archive=None):
    workspace = tomllib.loads(snapshot["Cargo.toml"].decode())["workspace"]
    version = workspace["package"]["version"]
    core = unpack(core_archive, f"qrcode-barcode-scanner-{version}", "core")
    source = subfiles(snapshot, CORE)
    validate_core(core, source, workspace, revision, snapshot["LICENSE"])
    require((gs1_archive is not None) == has_gs1(snapshot),
            "a GS1 crate archive is required exactly when the candidate holds the GS1 crate")
    if gs1_archive is not None:
        gs1 = unpack(gs1_archive, f"{GS1_PACKAGE}-{version}", "GS1 crate")
        gs1_source = subfiles(snapshot, GS1)
        validate_gs1(gs1, gs1_source, workspace, revision, snapshot["LICENSE"])
    files = subfiles(snapshot, BINDING)
    validate_binding_license(files.get("LICENSE"), snapshot)
    text = files["rust/Cargo.toml"].decode()
    binding = tomllib.loads(text)
    require(binding["package"]["version"] == version, "binding/core version mismatch")
    require(re.search(r"^version:\s*" + re.escape(version) + r"\s*$", files["pubspec.yaml"].decode(), re.M),
            "pubspec/core version mismatch")
    problems = screenshot_problems(files["pubspec.yaml"].decode(), files)
    require(not problems, "pubspec screenshots: " + "; ".join(problems))
    problems = template_problems(files["pubspec.yaml"].decode(), files)
    require(not problems, "template leftovers: " + "; ".join(problems))
    dependency = binding["dependencies"]["scanner-core"]
    require(dependency.get("package") == "qrcode-barcode-scanner"
            and dependency.get("path") == "../../../crates/qrcode-ai-scanner", "unexpected scanner-core dependency")
    require(METADATA not in binding["package"].get("metadata", {}), "binding already staged")
    rewritten, count = re.subn(r'(scanner-core\s*=\s*\{[^\n]*?\bpath\s*=\s*)"[^"]+"',
                              r'\1"vendor/qrcode-barcode-scanner"', text)
    require(count == 1, "cannot rewrite exactly one scanner-core.path")
    metadata = {"candidate": revision, "core-version": version, "core-content-sha256": digest(core),
                "core-source-sha256": digest(source), "core-archive-sha256": hashlib.sha256(core_archive).hexdigest()}
    if gs1_archive is not None:
        metadata |= {"gs1-content-sha256": digest(gs1), "gs1-source-sha256": digest(gs1_source),
                     "gs1-archive-sha256": hashlib.sha256(gs1_archive).hexdigest()}
    rewritten += f"\n[package.metadata.{METADATA}]\n"
    rewritten += "".join(f"{key} = {json.dumps(value)}\n" for key, value in metadata.items())
    if gs1_archive is not None:
        require("patch" not in binding, "review the binding's own [patch] before staging")
        rewritten += f'\n[patch.crates-io]\n{GS1_PACKAGE} = {{ path = "vendor/qrcode-ai-gs1" }}\n'
    files["rust/Cargo.toml"] = rewritten.encode()
    require(".pubignore" not in files, "review existing .pubignore before staging")
    files[".pubignore"] = files.get(".gitignore", b"") + PUBIGNORE_CORE + (PUBIGNORE_GS1 if gs1_archive else b"")
    files.update({f"{VENDOR}/{name}": data for name, data in core.items()})
    if gs1_archive is not None:
        files.update({f"{GS1_VENDOR}/{name}": data for name, data in gs1.items()})
    validate_paths(files)
    require(files["rust/Cargo.lock"] == snapshot[f"{BINDING}/rust/Cargo.lock"], "binding lockfile changed")
    return files, metadata | {"package-content-sha256": digest(files)}


def candidate_snapshot(root, revision):
    return read_archive(subprocess.check_output(
        ["git", "archive", "--format=tar", revision, "Cargo.toml", "LICENSE", CORE, GS1, BINDING], cwd=root))


def verify_staged(files, snapshot, revision, *, unpublished_example_lock=False):
    """Check source/cache identity; only a proven unpublished app lock may vary."""
    core = subfiles(files, VENDOR)
    workspace = tomllib.loads(snapshot["Cargo.toml"].decode())["workspace"]
    validate_core(core, subfiles(snapshot, CORE), workspace, revision, snapshot["LICENSE"])
    manifest = tomllib.loads(files["rust/Cargo.toml"].decode())
    metadata = manifest["package"]["metadata"][METADATA]
    require(metadata["candidate"] == revision, "staged candidate mismatch")
    require(metadata["core-content-sha256"] == digest(core), "bundled core content digest mismatch")
    require(metadata["core-source-sha256"] == digest(subfiles(snapshot, CORE)), "bundled core source digest mismatch")
    require(metadata["core-version"] == workspace["package"]["version"], "bundled core version mismatch")
    require(re.fullmatch(r"[0-9a-f]{64}", metadata["core-archive-sha256"]), "invalid core archive digest")
    gs1 = has_gs1(snapshot)
    if gs1:
        vendored = subfiles(files, GS1_VENDOR)
        require(vendored, "bundled GS1 crate missing")
        validate_gs1(vendored, subfiles(snapshot, GS1), workspace, revision, snapshot["LICENSE"])
        require(metadata.get("gs1-content-sha256") == digest(vendored), "bundled GS1 crate content digest mismatch")
        require(metadata.get("gs1-source-sha256") == digest(subfiles(snapshot, GS1)),
                "bundled GS1 crate source digest mismatch")
        require(re.fullmatch(r"[0-9a-f]{64}", metadata.get("gs1-archive-sha256", "")), "invalid GS1 archive digest")
        require(manifest.pop("patch", None) == GS1_PATCH, "staged GS1 crates.io patch mismatch")
    else:
        require(not subfiles(files, GS1_VENDOR) and not any(key.startswith("gs1-") for key in metadata),
                "a GS1 crate staged for a candidate without one")
    binding = subfiles(snapshot, BINDING)
    require(files.get(".pubignore") == binding.get(".gitignore", b"") + PUBIGNORE_CORE + (PUBIGNORE_GS1 if gs1 else b""),
            "staged pubignore mismatch")
    canonical = tomllib.loads(binding["rust/Cargo.toml"].decode())
    manifest["package"]["metadata"].pop(METADATA)
    if not manifest["package"]["metadata"]:
        manifest["package"].pop("metadata")
    require(manifest["dependencies"]["scanner-core"]["path"] == "vendor/qrcode-barcode-scanner", "wrong bundled core path")
    manifest["dependencies"]["scanner-core"]["path"] = canonical["dependencies"]["scanner-core"]["path"]
    require(manifest == canonical, "staged binding manifest changed beyond path and bundle metadata")
    validate_binding_license(files.get("LICENSE"), snapshot)
    for name, data in binding.items():
        if name == "example/pubspec.lock" and unpublished_example_lock:
            continue
        if name != "rust/Cargo.toml":
            require(files.get(name) == data, f"staged binding source mismatch: {name}")
    validate_paths(files)
    return metadata


def fixture(version="0.9.0"):
    revision = "a" * 40
    original = b'[package]\nname = "qrcode-barcode-scanner"\nversion.workspace = true\nlicense.workspace = true\n'
    workspace = b'[workspace.package]\nversion = "0.9.0"\nlicense = "MIT"\n'
    manifest = b'[package]\nname = "qrcode-barcode-scanner"\nversion = "0.9.0"\nlicense = "MIT"\n'
    notices = b"# Notices\n\n```text\nrqrr\n```\n\n```text\nquirc -- isc\n```\n\nThe rest.\n"
    core = {"Cargo.toml": manifest, "Cargo.toml.orig": original, "LICENSE": b"license\n",
            "LICENSE-APACHE-2.0": b"apache\n", "THIRD-PARTY.md": notices,
            "src/lib.rs": b"pub fn value() -> u32 { 1 }\n", "Cargo.lock": b"version = 4\n",
            ".cargo_vcs_info.json": json.dumps({"git": {"sha1": revision}, "path_in_vcs": CORE}).encode()}
    binding = b'[package]\nname = "qrcode_ai_scanner"\nversion = "0.9.0"\n[dependencies]\nscanner-core = { package = "qrcode-barcode-scanner", path = "../../../crates/qrcode-ai-scanner", features = ["serde"] }\n'
    snapshot = {"Cargo.toml": workspace, "LICENSE": b"license\n", f"{CORE}/Cargo.toml": original,
                f"{CORE}/LICENSE": b"license\n", f"{CORE}/LICENSE-APACHE-2.0": b"apache\n",
                f"{CORE}/THIRD-PARTY.md": notices, f"{CORE}/src/lib.rs": core["src/lib.rs"],
                f"{BINDING}/LICENSE": flutter_license(b"license\n", b"apache\n", b"quirc -- isc\n"),
                f"{BINDING}/pubspec.yaml": b"version: 0.9.0\n",
                f"{BINDING}/rust/Cargo.toml": binding, f"{BINDING}/rust/Cargo.lock": b"version = 4\n"}
    core = {name: data.replace(b"0.9.0", version.encode()) for name, data in core.items()}
    snapshot = {name: data.replace(b"0.9.0", version.encode()) for name, data in snapshot.items()}
    return core, snapshot, revision


def self_test():
    class StagingTests(unittest.TestCase):
        def setUp(self):
            self.core, self.snapshot, self.revision = fixture()

        def pack(self, core=None):
            return archive_bytes({f"qrcode-barcode-scanner-0.9.0/{name}": data
                                  for name, data in (core or self.core).items()})

        def test_identity_and_determinism(self):
            first, receipt = bundle(self.pack(), self.snapshot, self.revision)
            second, repeated = bundle(self.pack(), self.snapshot, self.revision)
            self.assertEqual(first, second)
            self.assertEqual(receipt, repeated)
            self.assertEqual(archive_bytes(first), archive_bytes(second))
            self.assertEqual(archive_bytes(first)[4:10], b"\x00\x00\x00\x00\x02\xff")
            self.assertEqual(read_archive(archive_bytes(first)), first)
            self.assertEqual(first["rust/Cargo.lock"], self.snapshot[f"{BINDING}/rust/Cargo.lock"])
            verify_staged(first, self.snapshot, self.revision)

        def test_core_only_change_invalidates_root_manifest(self):
            before, _ = bundle(self.pack(), self.snapshot, self.revision)
            self.core["src/lib.rs"] = b"pub fn value() -> u32 { 2 }\n"
            self.snapshot[f"{CORE}/src/lib.rs"] = self.core["src/lib.rs"]
            after, _ = bundle(self.pack(), self.snapshot, self.revision)
            self.assertNotEqual(before["rust/Cargo.toml"], after["rust/Cargo.toml"])
            self.assertNotEqual(digest(before), digest(after))

        def test_candidate_analyzer_options_need_no_sdk_migration(self):
            for relative, existing in (("", ["cargokit/**", "rust_builder/**", "lib/src/rust/**"]),
                                       ("example", [])):
                with self.subTest(project=relative or "binding"):
                    project = ROOT / BINDING / relative
                    text = (project / "analysis_options.yaml").read_text()
                    analyzer = re.search(r"(?m)^analyzer:\n((?:[ \t].*\n|\n)*)", text)
                    actual = re.findall(r"(?m)^    - (\S+)\s*$", analyzer.group(1)) if analyzer else []
                    platforms = ("android", "ios", "web", "windows", "macos", "linux")
                    expected = existing + ["build/**"] + [f"{name}/**" for name in platforms
                                                          if (project / name).is_dir()]
                    self.assertEqual(actual, expected)
                    self.assertIn("include: package:flutter_lints/flutter.yaml\n", text)

        def test_example_lock_names_current_path_dependency(self):
            version = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]["package"]["version"]
            pubspec = (ROOT / BINDING / "pubspec.yaml").read_text()
            package = re.search(r"(?m)^name:[ \t]*(['\"]?)([a-z_][a-z0-9_]*)\1[ \t]*$", pubspec)
            self.assertIsNotNone(package, "the binding pubspec has no top-level package name")
            lock = (ROOT / BINDING / "example/pubspec.lock").read_text()
            entry = re.search(rf"(?m)^  {package.group(2)}:\n((?: {{4}}.*\n)*)", lock)
            self.assertIsNotNone(entry, f"the example lock has no {package.group(2)} entry")
            entry = entry.group(1)
            self.assertIn('      path: ".."\n', entry)
            self.assertIn('    source: path\n', entry)
            self.assertIn(f'    version: "{version}"\n', entry)

        def test_candidate_pod_takes_the_pubspec_version(self):
            # An app's Podfile.lock records the version the iOS podspec gives the pod. The podspec
            # reads it from the pubspec and spells none: a spelled one stayed behind the package.
            # flutter.yml's build-ios checks the version CocoaPods records.
            podspec = (ROOT / BINDING / "ios/qr_barcode_scanner.podspec").read_text()
            self.assertEqual(re.findall(r"(?m)^\s*s\.version\s*=\s*(.*?)\s*$", podspec),
                             ["pubspec.fetch('version')"])
            self.assertEqual(re.findall(r"(?m)^pubspec\s*=\s*(.*?)\s*$", podspec),
                             ["YAML.safe_load(File.read(File.expand_path('../pubspec.yaml', __dir__)))"])

        def test_candidate_holds_no_template_leftover(self):
            root = ROOT / BINDING
            names = subprocess.check_output(["git", "ls-files", "-z", "."], cwd=root, text=True).split("\0")
            files = {name: (root / name).read_bytes() for name in names if name and (root / name).is_file()}
            self.assertEqual(pubspec_platforms((root / "pubspec.yaml").read_text()), ["android", "ios"])
            self.assertEqual(template_problems((root / "pubspec.yaml").read_text(), files), [])

        def test_template_leftovers_are_refused(self):
            pubspec = "version: 0.9.0\nflutter:\n  plugin:\n    platforms:\n      ios:\n        ffiPlugin: true\n"
            clean = {"pubspec.yaml": b"", "ios/plugin.podspec": b"", "rust/src/lib.rs": b"", "lib/a.dart": b"",
                     "example/macos/Runner.swift": b"", "cargokit/cmake/cargokit.cmake": b""}
            self.assertEqual(template_problems(pubspec, clean), [])
            self.assertEqual(template_problems("version: 0.9.0\n", {"README.md": b""}), [])
            for needle, text, name, data in (
                    ("macos/: the pubspec declares no macos", pubspec, "macos/plugin.podspec", b""),
                    ("linux/: the pubspec declares no linux", pubspec, "linux/CMakeLists.txt", b""),
                    ("windows/: the pubspec declares no windows", pubspec, "windows/.gitignore", b""),
                    ("src/: ", pubspec, "src/CMakeLists.txt", b""),
                    ("ios/Classes/plugin.c: the sample function", pubspec, "ios/Classes/plugin.c",
                     b"int sum_long_running(int a, int b) { return a + b; }\n"),
                    ("android: declared", pubspec + "      android:\n        ffiPlugin: true\n", "README.md", b"")):
                with self.subTest(needle=needle):
                    problems = template_problems(text, clean | {name: data})
                    self.assertEqual(len(problems), 1, problems)
                    self.assertIn(needle, problems[0])
            with self.assertRaisesRegex(ValueError, "template leftovers: .*windows/"):
                bundle(self.pack(), self.snapshot | {f"{BINDING}/windows/CMakeLists.txt": b"x\n"}, self.revision)

        def test_candidate_screenshots_follow_pub_rules(self):
            root = ROOT / BINDING
            pubspec = (root / "pubspec.yaml").read_text()
            files = {path.relative_to(root).as_posix(): path.read_bytes()
                     for path in (root / SCREENSHOTS).rglob("*") if path.is_file()}
            files |= {path: (root / path).read_bytes()
                      for _, path in pubspec_screenshots(pubspec) if (root / path).is_file()}
            self.assertEqual(screenshot_problems(pubspec, files), [])

        def test_screenshots_ship_and_follow_pub_rules(self):
            png, path = b"\x89PNG\r\n\x1a\n" + bytes(16), "doc/screenshots/example.png"
            webp = b"RIFF" + bytes(4) + b"WEBPVP8 "

            def entry(where=path, description="The example after a scan."):
                return f"  - description: {description}\n    path: {where}\n"

            def pubspec(*entries):
                return "version: 0.9.0\nscreenshots:\n" + "".join(entries) + "\nflutter:\n  plugin: {}\n"

            staged, _ = bundle(self.pack(), self.snapshot | {
                f"{BINDING}/pubspec.yaml": pubspec(entry()).encode(), f"{BINDING}/{path}": png}, self.revision)
            self.assertEqual(staged[path], png)
            quoted = ("  - description: 'It''s the example: after a scan.'\n"
                      '    path: "doc/screenshots/example.webp"\n')
            self.assertEqual(pubspec_screenshots(pubspec(quoted)),
                             [("It's the example: after a scan.", "doc/screenshots/example.webp")])
            self.assertEqual(screenshot_problems(pubspec(quoted), {"doc/screenshots/example.webp": webp}), [])
            self.assertEqual(screenshot_problems("version: 0.9.0\n", {"README.md": b"readme\n"}), [])
            for needle, text, files in (
                    ("not in the package's files", pubspec(entry()), {}),
                    ("a description of 161 characters", pubspec(entry(description="x" * 161)), {path: png}),
                    ("a description of 0 characters", pubspec(entry(description="''")), {path: png}),
                    ("without a colon", pubspec(entry("doc/screenshots/a:b.png")), {"doc/screenshots/a:b.png": png}),
                    ("inside the package", pubspec(entry("../outside.png")), {}),
                    ("inside the package", pubspec(entry("/doc/screenshots/example.png")), {path: png}),
                    ("file name", pubspec(entry("doc/screenshots/example.bmp")), {"doc/screenshots/example.bmp": png}),
                    ("not a PNG image", pubspec(entry()), {path: b"GIF89a" + bytes(16)}),
                    ("not a WEBP image", pubspec(entry("doc/screenshots/a.webp")), {"doc/screenshots/a.webp": b"RIFF"}),
                    ("above pub.dev's", pubspec(entry()), {path: png + bytes(MAX_SCREENSHOT_BYTES)}),
                    ("at most 10", pubspec(*(entry(f"doc/screenshots/{i}.png") for i in range(11))),
                     {f"doc/screenshots/{i}.png": png for i in range(11)}),
                    ("declared twice", pubspec(entry(), entry()), {path: png}),
                    ("does not declare", "version: 0.9.0\n", {"doc/screenshots/extra.png": png}),
                    ("does not declare", pubspec(entry()), {path: png, "doc/screenshots/extra.png": png}),
                    ("one block list", "screenshots: []\n", {}),
                    ("unreadable scalar", pubspec("  - description: >\n      folded\n    path: x.png\n"), {}),
                    ("unreadable line", pubspec("  - description: a\n    path: x.png\n    note: b\n"), {}),
                    ("a description and a path", pubspec("  - path: x.png\n"), {}),
                    ("empty list", "screenshots:\nflutter: {}\n", {})):
                with self.subTest(needle=needle, text=text):
                    problems = screenshot_problems(text, files)
                    self.assertTrue(any(needle in problem for problem in problems), problems)
            with self.assertRaisesRegex(ValueError, "pubspec screenshots: doc/screenshots/example.png: not in"):
                bundle(self.pack(), self.snapshot | {f"{BINDING}/pubspec.yaml": pubspec(entry()).encode()},
                       self.revision)

        def test_identity_mismatches(self):
            for name, value in (("src/lib.rs", b"old registry core"), ("LICENSE", b"other"),
                                ("Cargo.toml.orig", b"other"), ("Cargo.toml", self.core["Cargo.toml"].replace(b"0.9.0", b"0.8.0")),
                                (".cargo_vcs_info.json", b'{"git":{"sha1":"old"}}')):
                with self.subTest(name=name), self.assertRaises((ValueError, KeyError)):
                    bundle(self.pack(self.core | {name: value}), self.snapshot, self.revision)
            for name, value in ((f"{BINDING}/pubspec.yaml", b"version: 0.8.0\n"),
                                (f"{BINDING}/LICENSE", b"wrong")):
                with self.subTest(name=name), self.assertRaises(ValueError):
                    bundle(self.pack(), self.snapshot | {name: value}, self.revision)

        def test_binding_license_is_the_mit_text_then_the_apache_text_then_the_isc_text(self):
            # pana reads one LICENSE: the binding's holds the three texts, in this order, byte for byte.
            mit, apache = self.snapshot["LICENSE"], self.snapshot[f"{CORE}/LICENSE-APACHE-2.0"]
            isc = isc_text(self.snapshot[f"{CORE}/THIRD-PARTY.md"])
            staged, _ = bundle(self.pack(), self.snapshot, self.revision)
            self.assertEqual(staged["LICENSE"], b"license\n\napache\n\nquirc -- isc\n")
            verify_staged(staged, self.snapshot, self.revision)
            for label, wrong in (("the MIT text alone", mit), ("the Apache-2.0 text alone", apache),
                                 ("no ISC text", flutter_license(mit, apache)),
                                 ("no Apache-2.0 text", flutter_license(mit, isc)),
                                 ("two texts swapped", flutter_license(apache, mit, isc)),
                                 ("no separator", mit + apache + isc),
                                 ("another separator", b"\n---\n".join((mit, apache, isc))),
                                 ("a line between them", mit + b"\nApache-2.0:\n" + apache + b"\n" + isc)):
                self.assertNotEqual(wrong, staged["LICENSE"], label)
                candidate = self.snapshot | {f"{BINDING}/LICENSE": wrong}
                with self.subTest(label=label, entrypoint="bundle"), \
                        self.assertRaisesRegex(ValueError, "binding LICENSE mismatch"):
                    bundle(self.pack(), candidate, self.revision)
                # A stage that differs from its candidate, and a stage that copies a wrong candidate.
                for snapshot in (self.snapshot, candidate):
                    with self.subTest(label=label, entrypoint="verify_staged"), \
                            self.assertRaisesRegex(ValueError, "binding LICENSE mismatch"):
                        verify_staged(staged | {"LICENSE": wrong}, snapshot, self.revision)
            # The Apache-2.0 text is the core's: when it changes, the binding's LICENSE follows it.
            changed = b"apache, changed\n"
            core = self.core | {"LICENSE-APACHE-2.0": changed}
            candidate = self.snapshot | {f"{CORE}/LICENSE-APACHE-2.0": changed}
            with self.assertRaisesRegex(ValueError, "binding LICENSE mismatch"):
                bundle(self.pack(core), candidate, self.revision)
            bundle(self.pack(core), candidate | {f"{BINDING}/LICENSE": flutter_license(mit, changed, isc)},
                   self.revision)
            for source in ("LICENSE-APACHE-2.0", "THIRD-PARTY.md"):
                without = {name: data for name, data in self.snapshot.items() if name != f"{CORE}/{source}"}
                with self.subTest(without=source), \
                        self.assertRaisesRegex(ValueError, f"no crates/qrcode-ai-scanner/{source}"):
                    validate_binding_license(staged["LICENSE"], without)
            # The ISC text is the one block that opens with quirc's name.
            notices = self.snapshot[f"{CORE}/THIRD-PARTY.md"]
            for label, wrong in (("no block", notices.replace(b"quirc -- ", b"another ")), ("two blocks", notices * 2)):
                with self.subTest(label=label), self.assertRaisesRegex(ValueError, "not once"):
                    isc_text(wrong)

        def test_refuses_previous_core_name(self):
            previous = archive_bytes({f"qrcode-ai-scanner-0.9.0/{name}": data for name, data in self.core.items()})
            with self.assertRaisesRegex(ValueError, "core archive name/version mismatch"):
                bundle(previous, self.snapshot, self.revision)
            for name in ("Cargo.toml", "Cargo.toml.orig"):
                self.core[name] = self.core[name].replace(b'"qrcode-barcode-scanner"', b'"qrcode-ai-scanner"')
            self.snapshot[f"{CORE}/Cargo.toml"] = self.core["Cargo.toml.orig"]
            with self.assertRaisesRegex(ValueError, "wrong core package"):
                bundle(self.pack(), self.snapshot, self.revision)

        def test_malicious_archives(self):
            for name, kind in (("../escape", tarfile.REGTYPE), ("/absolute", tarfile.REGTYPE),
                               ("a/../../escape", tarfile.REGTYPE), ("a\\escape", tarfile.REGTYPE),
                               ("C:/escape", tarfile.REGTYPE), ("a//b", tarfile.REGTYPE),
                               ("a/./b", tarfile.REGTYPE), ("link", tarfile.SYMTYPE),
                               ("hard", tarfile.LNKTYPE), ("fifo", tarfile.FIFOTYPE)):
                stream = io.BytesIO()
                with tarfile.open(fileobj=stream, mode="w") as archive:
                    member = tarfile.TarInfo(name)
                    member.type, member.linkname = kind, "../outside"
                    archive.addfile(member, io.BytesIO())
                with self.subTest(name=name), self.assertRaises(ValueError):
                    read_archive(stream.getvalue())
            for names in (("a", "a"), ("A", "a"), ("a", "a/b")):
                stream = io.BytesIO()
                with tarfile.open(fileobj=stream, mode="w") as archive:
                    for name in names:
                        archive.addfile(tarfile.TarInfo(name), io.BytesIO())
                with self.subTest(names=names), self.assertRaises(ValueError):
                    read_archive(stream.getvalue())
            with self.assertRaises(ValueError):
                read_archive(gzip.decompress(self.pack()) + b"hidden")

        def test_extracts_the_archive_its_packing_job_hashed(self):
            with tempfile.TemporaryDirectory() as temp:
                archive, output = pathlib.Path(temp) / "stage.tar.gz", pathlib.Path(temp) / "package"
                archive.write_bytes(archive_bytes({"rust/src/lib.rs": b"pub fn scan() {}\n"}))
                packed = hashlib.sha256(archive.read_bytes()).hexdigest()
                for digest in ("", "0" * 63, packed.upper(), packed + "\n", f"{packed}  stage.tar.gz"):
                    with self.subTest(digest=digest), self.assertRaisesRegex(ValueError, "64 hexadecimal"):
                        extract(archive, digest, output)
                with self.assertRaisesRegex(ValueError, f"not the archive the stage job packed: sha256 {packed}"):
                    extract(archive, "0" * 64, output)
                self.assertFalse(output.exists())
                extract(archive, packed, output)
                self.assertEqual(read_tree(output), {"rust/src/lib.rs": b"pub fn scan() {}\n"})

        def test_normalized_dependencies(self):
            self.snapshot["Cargo.toml"] += b'\n[workspace.dependencies]\nserde = "1"\n'
            original = self.snapshot[f"{CORE}/Cargo.toml"] + b'\n[dependencies]\nserde.workspace = true\n'
            self.snapshot[f"{CORE}/Cargo.toml"] = original
            self.core["Cargo.toml.orig"] = original
            self.core["Cargo.toml"] += b'\n[dependencies.serde]\nversion = "1"\n'
            bundle(self.pack(), self.snapshot, self.revision)
            self.core["Cargo.toml"] = self.core["Cargo.toml"].replace(b'version = "1"', b'version = "2"')
            with self.assertRaisesRegex(ValueError, "dependencies mismatch"):
                bundle(self.pack(), self.snapshot, self.revision)

        def assert_manifest_rejected(self, suffix):
            altered = self.core | {"Cargo.toml": self.core["Cargo.toml"] + suffix}
            with self.subTest(entrypoint="bundle"), self.assertRaisesRegex(ValueError, "normalized core"):
                bundle(self.pack(altered), self.snapshot, self.revision)
            staged, _ = bundle(self.pack(), self.snapshot, self.revision)
            staged[f"{VENDOR}/Cargo.toml"] = altered["Cargo.toml"]
            staged["rust/Cargo.toml"] = staged["rust/Cargo.toml"].replace(digest(self.core).encode(), digest(altered).encode())
            with self.subTest(entrypoint="verify_staged"), self.assertRaisesRegex(ValueError, "normalized core"):
                verify_staged(staged, self.snapshot, self.revision)

        def test_rejects_library_semantic_injection(self):
            self.assert_manifest_rejected(b'\n[lib]\npath = "src/lib.rs"\nproc-macro = true\n')

        def test_rejects_target_dependency_injection(self):
            self.assert_manifest_rejected(b'\n[target.\'cfg(unix)\'.dependencies]\ntampered = "1"\n')

        def test_rejects_other_manifest_semantic_changes(self):
            for suffix in (
                b'\n[lib]\nname = "different"\npath = "src/lib.rs"\n',
                b'\n[lib]\npath = "src/lib.rs"\ncrate-type = ["proc-macro"]\n',
                b'\n[lib]\npath = "src/lib.rs"\nharness = false\n',
                b'\n[lib]\npath = "src/lib.rs"\nedition = "2024"\n',
                b'\n[target.\'cfg(unix)\'.build-dependencies]\ntampered = "1"\n',
                b'\n[target.\'cfg(unix)\'.dev-dependencies]\ntampered = "1"\n',
                b'\n[[bin]]\nname = "injected"\npath = "src/lib.rs"\n',
                b'\n[profile.release]\npanic = "abort"\n',
                b'\n[patch.crates-io]\nserde = { git = "https://example.invalid/injected" }\n',
            ):
                with self.subTest(suffix=suffix):
                    self.assert_manifest_rejected(suffix)

        def test_accepts_cargo_target_and_inheritance_expansion(self):
            self.snapshot["Cargo.toml"] += (b'edition = "2024"\n[workspace.dependencies]\n'
                                           b'serde = { version = "1", features = ["std"], default-features = false }\n'
                                           b'[workspace.lints.rust]\nmissing_docs = "warn"\n')
            original = self.core["Cargo.toml.orig"] + (
                b'edition.workspace = true\n'
                b'[target.\'cfg(unix)\'.dependencies]\nserde = { workspace = true, features = ["derive"] }\n'
                b'[lints]\nworkspace = true\n[[bench]]\nname = "decode"\nharness = false\n')
            self.core["Cargo.toml.orig"] = original
            self.snapshot[f"{CORE}/Cargo.toml"] = original
            for name in ("src/bin/tool.rs", "examples/demo/main.rs", "tests/sample.rs", "benches/decode.rs"):
                self.core[name] = b"fn main() {}\n"
                self.snapshot[f"{CORE}/{name}"] = self.core[name]
            self.core["Cargo.toml"] += (
                b'edition = "2024"\nbuild = false\nreadme = false\n'
                b'autolib = false\nautobins = false\nautoexamples = false\nautotests = false\nautobenches = false\n'
                b'[lib]\nname = "qrcode_barcode_scanner"\npath = "src/lib.rs"\n'
                b'[[bin]]\nname = "tool"\npath = "src/bin/tool.rs"\n'
                b'[[example]]\nname = "demo"\npath = "examples/demo/main.rs"\n'
                b'[[test]]\nname = "sample"\npath = "tests/sample.rs"\n'
                b'[[bench]]\nname = "decode"\npath = "benches/decode.rs"\nharness = false\n'
                b'[target.\'cfg(unix)\'.dependencies.serde]\nversion = "1"\n'
                b'features = ["std", "derive"]\ndefault-features = false\n'
                b'[lints.rust]\nmissing_docs = "warn"\n')
            staged, _ = bundle(self.pack(), self.snapshot, self.revision)
            verify_staged(staged, self.snapshot, self.revision)
            for old, replacement in ((b'version = "1"', b'version = "2"'),
                                     (b'harness = false', b'harness = true'),
                                     (b'features = ["std", "derive"]', b'features = ["std"]')):
                altered = self.core | {"Cargo.toml": self.core["Cargo.toml"].replace(old, replacement)}
                with self.subTest(replacement=replacement), self.assertRaisesRegex(ValueError, "normalized core"):
                    bundle(self.pack(altered), self.snapshot, self.revision)

        def test_accepts_candidate_declared_library_semantics(self):
            declaration = b'\n[lib]\nproc-macro = true\n'
            self.core["Cargo.toml.orig"] += declaration
            self.snapshot[f"{CORE}/Cargo.toml"] += declaration
            self.core["Cargo.toml"] += declaration + b'name = "qrcode_barcode_scanner"\npath = "src/lib.rs"\n'
            staged, _ = bundle(self.pack(), self.snapshot, self.revision)
            verify_staged(staged, self.snapshot, self.revision)

        def configure_lints(self, inherited=True):
            original = (b'[lints.rust]\nmissing_docs = "warn"\n'
                        b'unexpected_cfgs = { level = "warn", check-cfg = ["cfg(fuzzing)"] }\n'
                        b'[lints.clippy]\nunwrap_used = "deny"\nexpect_used = "deny"\n'
                        b'pedantic = { level = "warn", priority = -1 }\n')
            if inherited:
                self.snapshot["Cargo.toml"] += original.replace(b'[lints.', b'[workspace.lints.')
                original = b'[lints]\nworkspace = true\n'
            self.core["Cargo.toml.orig"] += original
            self.snapshot[f"{CORE}/Cargo.toml"] += original
            self.core["Cargo.toml"] += (
                b'[lints.clippy]\nexpect_used = "deny"\nunwrap_used = "deny"\n'
                b'[lints.clippy.pedantic]\nlevel = "warn"\npriority = -1\n'
                b'[lints.rust]\nmissing_docs = "warn"\n'
                b'[lints.rust.unexpected_cfgs]\nlevel = "warn"\npriority = 0\ncheck-cfg = ["cfg(fuzzing)"]\n')

        def test_accepts_cargo_table_lint_priority_expansion(self):
            for inherited in (True, False):
                with self.subTest(inherited=inherited):
                    self.core, self.snapshot, self.revision = fixture()
                    self.configure_lints(inherited)
                    staged, _ = bundle(self.pack(), self.snapshot, self.revision)
                    verify_staged(staged, self.snapshot, self.revision)
                    lints = tomllib.loads(subfiles(staged, VENDOR)["Cargo.toml"].decode())["lints"]
                    self.assertEqual(lints["rust"]["unexpected_cfgs"],
                                     {"level": "warn", "priority": 0, "check-cfg": ["cfg(fuzzing)"]})
                    self.assertEqual(lints["clippy"]["pedantic"], {"level": "warn", "priority": -1})

        def test_rejects_lint_semantic_changes(self):
            self.configure_lints()
            staged, _ = bundle(self.pack(), self.snapshot, self.revision)
            for old, replacement in (
                (b'priority = 0', b'priority = 1'),
                (b'priority = 0', b'priority = -1'),
                (b'priority = 0', b'priority = false'),
                (b'priority = 0', b'priority = 0.0'),
                (b'priority = -1', b'priority = 0'),
                (b'priority = -1\n', b''),
                (b'check-cfg = ["cfg(fuzzing)"]', b'check-cfg = ["cfg(other)"]'),
                (b'check-cfg = ["cfg(fuzzing)"]\n', b''),
                (b'level = "warn"', b'level = "allow"'),
                (b'missing_docs = "warn"\n', b''),
                (b'missing_docs = "warn"', b'missing_docs = "warn"\nunsafe_code = "allow"'),
            ):
                altered = self.core | {"Cargo.toml": self.core["Cargo.toml"].replace(old, replacement)}
                with (self.subTest(replacement=replacement, entrypoint="bundle"),
                      self.assertRaisesRegex(ValueError, "normalized core")):
                    bundle(self.pack(altered), self.snapshot, self.revision)
                tampered = staged | {f"{VENDOR}/Cargo.toml": altered["Cargo.toml"],
                                     "rust/Cargo.toml": staged["rust/Cargo.toml"].replace(
                                         digest(self.core).encode(), digest(altered).encode())}
                with (self.subTest(replacement=replacement, entrypoint="verify_staged"),
                      self.assertRaisesRegex(ValueError, "normalized core")):
                    verify_staged(tampered, self.snapshot, self.revision)

        def test_recursive_path_dependencies(self):
            for section in ("dependencies", "dev-dependencies", "build-dependencies",
                            "target.'cfg(unix)'.dependencies", "patch.crates-io", "workspace.dependencies", "replace"):
                with self.subTest(section=section), self.assertRaisesRegex(ValueError, "escaping"):
                    validate_paths({"nested/Cargo.toml": f'[{section}]\nbad = {{ path = "../../outside" }}\n'.encode()})
            with self.assertRaisesRegex(ValueError, "missing"):
                validate_paths({"Cargo.toml": b'[dependencies]\nbad = { path = "absent" }\n'})
            validate_paths({"Cargo.toml": b'[dependencies]\ngood = { path = "nested" }\n', "nested/Cargo.toml": b""})

        def test_tampered_stage_and_links(self):
            staged, _ = bundle(self.pack(), self.snapshot, self.revision)
            for name, data in ((f"{VENDOR}/src/lib.rs", b"changed"), ("rust/Cargo.lock", b"changed"),
                               ("rust/Cargo.toml", staged["rust/Cargo.toml"].replace(b"vendor/qrcode", b"../qrcode"))):
                with self.subTest(name=name), self.assertRaises(ValueError):
                    verify_staged(staged | {name: data}, self.snapshot, self.revision)
            with tempfile.TemporaryDirectory() as temporary:
                root = pathlib.Path(temporary) / "stage"
                write_tree(root, staged)
                self.assertEqual(read_tree(root), staged)
                (root / "link").symlink_to(root / "LICENSE")
                with self.assertRaisesRegex(ValueError, "symlink"):
                    read_tree(root)
                (root / "link").unlink()
                os.link(root / "LICENSE", root / "hard")
                with self.assertRaisesRegex(ValueError, "hard link"):
                    read_tree(root)

        def add_gs1(self):
            """The candidate gains the GS1 crate, which the core names by path and, once packed, by
            version alone; returns the GS1 crate's packed archive."""
            original = b'[package]\nname = "qrcode-ai-gs1"\nversion.workspace = true\nlicense.workspace = true\n'
            gs1 = {"Cargo.toml": b'[package]\nname = "qrcode-ai-gs1"\nversion = "0.9.0"\nlicense = "MIT"\n',
                   "Cargo.toml.orig": original, "LICENSE": b"license\n", "src/lib.rs": b"pub fn gs1() {}\n",
                   "Cargo.lock": b"version = 4\n",
                   ".cargo_vcs_info.json": json.dumps({"git": {"sha1": self.revision}, "path_in_vcs": GS1}).encode()}
            self.snapshot |= {f"{GS1}/Cargo.toml": original, f"{GS1}/LICENSE": b"license\n",
                              f"{GS1}/src/lib.rs": gs1["src/lib.rs"]}
            dependency = b'\n[dependencies]\nqrcode-ai-gs1 = { version = "=0.9.0", path = "../qrcode-ai-gs1" }\n'
            self.snapshot[f"{CORE}/Cargo.toml"] += dependency
            self.core["Cargo.toml.orig"] += dependency
            self.core["Cargo.toml"] += b'\n[dependencies.qrcode-ai-gs1]\nversion = "=0.9.0"\n'
            return archive_bytes({f"qrcode-ai-gs1-0.9.0/{name}": data for name, data in gs1.items()})

        def test_gs1_crate_is_vendored_beside_the_core_and_patched_in(self):
            gs1_archive = self.add_gs1()
            with self.assertRaisesRegex(ValueError, "GS1 crate archive is required"):
                bundle(self.pack(), self.snapshot, self.revision)
            staged, receipt = bundle(self.pack(), self.snapshot, self.revision, gs1_archive)
            self.assertEqual(subfiles(staged, GS1_VENDOR)["src/lib.rs"], b"pub fn gs1() {}\n")
            manifest = tomllib.loads(staged["rust/Cargo.toml"].decode())
            self.assertEqual(manifest["patch"], GS1_PATCH)
            self.assertEqual(manifest["dependencies"]["scanner-core"]["path"], "vendor/qrcode-barcode-scanner")
            self.assertEqual(staged[".pubignore"], PUBIGNORE_CORE + PUBIGNORE_GS1)
            self.assertEqual(receipt["gs1-archive-sha256"], hashlib.sha256(gs1_archive).hexdigest())
            self.assertEqual(staged["rust/Cargo.lock"], self.snapshot[f"{BINDING}/rust/Cargo.lock"])
            self.assertEqual(verify_staged(staged, self.snapshot, self.revision)["gs1-content-sha256"],
                             digest(subfiles(staged, GS1_VENDOR)))
            patched = b'qrcode-ai-gs1 = { path = "vendor/qrcode-ai-gs1" }'
            self.assertEqual(staged["rust/Cargo.toml"].count(patched), 1)
            for name, data in ((f"{GS1_VENDOR}/src/lib.rs", b"changed"), (f"{GS1_VENDOR}/LICENSE", b"other"),
                               ("rust/Cargo.toml", staged["rust/Cargo.toml"].replace(patched, b'qrcode-ai-gs1 = { path = "../gs1" }')),
                               (".pubignore", PUBIGNORE_CORE)):
                with self.subTest(name=name), self.assertRaises(ValueError):
                    verify_staged(staged | {name: data}, self.snapshot, self.revision)
            unvendored = {name: data for name, data in staged.items() if not name.startswith(GS1_VENDOR + "/")}
            with self.assertRaisesRegex(ValueError, "bundled GS1 crate missing"):
                verify_staged(unvendored, self.snapshot, self.revision)
            with self.assertRaisesRegex(ValueError, "GS1 crate archive name/version mismatch"):
                bundle(self.pack(), self.snapshot, self.revision, self.pack())
            core, snapshot, revision = fixture()
            with self.assertRaisesRegex(ValueError, "GS1 crate archive is required"):
                bundle(self.pack(core), snapshot, revision, gs1_archive)
            plain, _ = bundle(self.pack(core), snapshot, revision)
            with self.assertRaisesRegex(ValueError, "a GS1 crate staged for a candidate without one"):
                verify_staged(plain | {f"{GS1_VENDOR}/src/lib.rs": b""}, snapshot, revision)

        def test_example_lock_identity_is_strict_by_default(self):
            self.snapshot[f"{BINDING}/example/pubspec.lock"] = b"original app lock\n"
            staged, _ = bundle(self.pack(), self.snapshot, self.revision)
            self.assertEqual(staged["example/pubspec.lock"], b"original app lock\n")
            altered = staged | {"example/pubspec.lock": b"runtime app lock\n"}
            with self.assertRaisesRegex(ValueError, "staged binding source mismatch: example/pubspec.lock"):
                verify_staged(altered, self.snapshot, self.revision)
            verify_staged(altered, self.snapshot, self.revision, unpublished_example_lock=True)

    return 0 if unittest.TextTestRunner(verbosity=2).run(unittest.defaultTestLoader.loadTestsFromTestCase(StagingTests)).wasSuccessful() else 1


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=pathlib.Path)
    parser.add_argument("--archive", type=pathlib.Path, help="write deterministic staged .tar.gz")
    parser.add_argument("--receipt", type=pathlib.Path)
    parser.add_argument("--core-archive", type=pathlib.Path)
    parser.add_argument("--gs1-archive", type=pathlib.Path, help="the packed GS1 crate, with --core-archive")
    parser.add_argument("--cargo-wrapper", help="invoke Cargo as WRAPPER cargo ...")
    parser.add_argument("--extract", type=pathlib.Path, help="safely extract a previously staged archive; no Cargo")
    parser.add_argument("--sha256", help="with --extract: the archive's expected SHA-256, 64 lowercase characters")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if not args.output:
        parser.error("--output is required")
    if (args.extract is None) != (args.sha256 is None):
        parser.error("--extract and --sha256 go together")
    if args.extract:
        extract(args.extract, args.sha256, args.output)
        return 0
    revision = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    subprocess.run(["git", "diff", "--exit-code", "HEAD", "--", CORE, GS1, BINDING, "Cargo.toml", "Cargo.lock",
                    "LICENSE"], cwd=ROOT, check=True, stdout=subprocess.DEVNULL)
    snapshot = candidate_snapshot(ROOT, revision)
    cargo = [args.cargo_wrapper, "cargo"] if args.cargo_wrapper else ["cargo"]
    archive, gs1_archive = args.core_archive, args.gs1_archive
    if archive is None:
        if gs1_archive is not None:
            parser.error("--gs1-archive goes with --core-archive")
        # One invocation packs the GS1 crate with the core: the core's packaged lockfile then
        # resolves the GS1 crate from this candidate, published or not.
        packages = ["-p", GS1_PACKAGE] if has_gs1(snapshot) else []
        subprocess.run([*cargo, "package", "--locked", "--no-verify", *packages, "-p", "qrcode-barcode-scanner"],
                       cwd=ROOT, check=True)
        metadata = json.loads(subprocess.check_output([*cargo, "metadata", "--no-deps", "--format-version", "1"], cwd=ROOT))
        version = tomllib.loads(snapshot["Cargo.toml"].decode())["workspace"]["package"]["version"]
        target = pathlib.Path(metadata["target_directory"]) / "package"
        archive = target / f"qrcode-barcode-scanner-{version}.crate"
        if packages:
            gs1_archive = target / f"{GS1_PACKAGE}-{version}.crate"
    files, receipt = bundle(archive.read_bytes(), snapshot, revision,
                            gs1_archive.read_bytes() if gs1_archive is not None else None)
    write_tree(args.output, files)
    if args.archive:
        packed = archive_bytes(files)
        args.archive.write_bytes(packed)
        receipt["package-archive-sha256"] = hashlib.sha256(packed).hexdigest()
    if args.receipt:
        args.receipt.write_text(json.dumps(receipt, indent=2) + "\n")
    print(json.dumps(receipt, indent=2))
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (ValueError, KeyError, OSError, tarfile.TarError, subprocess.CalledProcessError) as error:
        sys.exit(f"stage-flutter-package: {error}")
