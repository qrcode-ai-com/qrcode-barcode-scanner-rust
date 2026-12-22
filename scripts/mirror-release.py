#!/usr/bin/env python3
"""Copy a public release to a mirror, then read the mirror signed out and compare.

  mirror-release.py image --to REGISTRY/PATH [--version V] [--check]
  mirror-release.py files --out DIR [--version V]
  mirror-release.py files --check BASE_URL [--version V]
  mirror-release.py repository --to GIT_URL [--check]
  mirror-release.py --self-test

`image` copies the multi-platform index of the container image from GHCR, by digest, with every
manifest and layer it names. The digest is the one recorded in distribution/docker/v<V>, and
GHCR's tag must still name it. The mirror gets the same tag. A tag that already names another
digest is refused, never moved.

`files --out` downloads the files of the GitHub release, holds each to the size and SHA-256 of
distribution/releases/v<V>.json, and writes a README.md beside them. `files --check` downloads
them again from the mirror and compares.

`repository` pushes main and every tag without force. A mirror whose main left GitHub's history,
or whose tag names another object, is refused by Git itself. The mirror must then hold those
refs, each at GitHub's object, and no other branch or tag.

Every comparison reads the mirror without a credential, as a visitor does. To write, `image` uses
the login of `oras login` and `repository` the one of Git: this script reads, stores and prints
none. Exit 0 when the mirror equals the release, 1 when it does not, 2 for usage or a missing
tool. Stdlib only, Python >= 3.9; `image` needs oras 1.3 or later.
"""
import argparse
import hashlib
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import urllib.error
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parents[1]
GITHUB = "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust"
FOLDER_PAGE = ROOT / "distribution/sourceforge/FILES.md"
DIGEST = re.compile(r"sha256:[0-9a-f]{64}$")
ABSENT = ("not found", "name_unknown", "name unknown", "manifest_unknown", "manifest unknown")


class Refused(Exception):
    """The mirror, or the release it is copied from, is not what is recorded."""


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def newest_version():
    """The version of the newest container image recorded as public."""
    found = [path.parent.name[1:] for path in ROOT.glob("distribution/docker/v*/published.json")]
    return max(found, key=lambda text: [int(part) for part in text.split(".")])


# ---- image

def recorded_image(version, root=ROOT):
    record = json.loads((root / f"distribution/docker/v{version}/published.json").read_text())
    if record["version"] != version or not DIGEST.match(record["index"]):
        raise Refused(f"the record of image {version} is not usable")
    return record["image"], record["index"]


def is_local(reference):
    return reference.split("/")[0].split(":")[0] in ("localhost", "127.0.0.1")


class Oras:
    """The oras command, signed out unless the caller asks for the stored login."""

    def __init__(self, folder):
        self.empty = pathlib.Path(folder) / "signed-out.json"
        self.empty.write_text("{}\n")

    def run(self, *arguments, signed_in=False):
        login = [] if signed_in else ["--registry-config", str(self.empty)]
        plain = ["--plain-http"] if is_local(arguments[-1]) else []
        return subprocess.run(["oras", *arguments[:-1], *login, *plain, arguments[-1]], capture_output=True)

    def read(self, *arguments):
        done = self.run(*arguments)
        if done.returncode:
            raise Refused(f"{arguments[-1]} does not answer signed out: {done.stderr.decode().strip()}")
        return done.stdout

    def tag(self, reference, signed_in=False):
        """The digest a tag names, None when there is no such tag."""
        done = self.run("resolve", reference, signed_in=signed_in)
        message = done.stderr.decode().strip()
        if done.returncode == 0:
            return done.stdout.decode().strip()
        if any(word in message.lower() for word in ABSENT):
            return None
        raise Refused(f"cannot read {reference}: {message}")

    def copy(self, source, target):
        plain = ["--to-plain-http"] if is_local(target) else []
        done = subprocess.run(["oras", "cp", "--no-tty", "--from-registry-config", str(self.empty), *plain,
                               source, target])
        if done.returncode:
            raise Refused(f"the copy to {target} failed")


def held(data, digest, name):
    """DATA when it is the bytes DIGEST names."""
    if f"sha256:{sha256(data)}" != digest:
        raise Refused(f"{name} is sha256:{sha256(data)}, not {digest}")
    return data


def compare_image(oras, target, version, index):
    """Read the mirror's tag, index, manifests, configurations and layers. Returns what it holds."""
    named = oras.tag(f"{target}:{version}")
    if named != index:
        raise Refused(f"{target}:{version} is {named or 'absent'}, not {index}")
    listing = json.loads(held(oras.read("manifest", "fetch", f"{target}@{index}"), index, "the index"))
    platforms, blobs = [], {}
    for item in listing["manifests"]:
        manifest = json.loads(held(oras.read("manifest", "fetch", f"{target}@{item['digest']}"),
                                   item["digest"], "a manifest"))
        platforms.append("{os}/{architecture}".format(**item["platform"]))
        blobs.update({blob["digest"]: blob["size"] for blob in [manifest["config"], *manifest["layers"]]})
    for digest, size in sorted(blobs.items()):
        try:
            found = json.loads(oras.read("blob", "fetch", "--descriptor", f"{target}@{digest}"))
        except Refused:
            # Amazon ECR Public answers 401 to a signed-out HEAD of a layer, and serves its bytes to a GET.
            data = held(oras.read("blob", "fetch", "--output", "-", f"{target}@{digest}"), digest, "a layer")
            found = {"digest": digest, "size": len(data)}
        if (found["digest"], found["size"]) != (digest, size):
            raise Refused(f"the mirror answers {found} for the layer {digest} of {size} bytes")
    return platforms, len(blobs)


def mirror_image(target, version, check_only):
    if shutil.which("oras") is None:
        raise SystemExit("oras is not installed: https://oras.land/docs/installation")
    source, index = recorded_image(version)
    with tempfile.TemporaryDirectory() as folder:
        oras = Oras(folder)
        named = oras.tag(f"{source}:{version}")
        if named != index:
            raise Refused(f"{source}:{version} is {named or 'absent'}, not the recorded {index}")
        if not check_only:
            present = oras.tag(f"{target}:{version}", signed_in=True)
            if present not in (None, index):
                raise Refused(f"{target}:{version} already names {present}: a published tag is never moved")
            if present is None:
                oras.copy(f"{source}@{index}", f"{target}:{version}")
        platforms, blobs = compare_image(oras, target, version, index)
    print(f"ok    {target}:{version} is {index} ({', '.join(platforms)}, {blobs} layers and configurations)")


# ---- files

def recorded_files(version, root=ROOT):
    """{name: (sha256, size)} of every file of the GitHub release, its SHA256SUMS included."""
    release = json.loads((root / f"distribution/releases/v{version}.json").read_text())["release"]
    files = {name: (item["sha256"], item["size"]) for name, item in release["assets"].items()}
    sums = release["checksums"]
    files[sums["name"]] = (sums["sha256"], sums["size"])
    return release["download"], files


def download(url):
    request = urllib.request.Request(url, headers={"User-Agent": "mirror-release/1"})
    try:
        with urllib.request.urlopen(request, timeout=300) as answer:
            return answer.read()
    except (urllib.error.URLError, OSError) as error:
        raise Refused(f"{url} does not answer: {error}") from None


def fetch_files(base, files):
    """Every file from BASE, each one held to its recorded size and SHA-256."""
    found, problems = {}, []
    for name, (digest, size) in sorted(files.items()):
        try:
            data = download(base.rstrip("/") + "/" + name)
        except Refused as error:
            problems.append(str(error))
            continue
        if len(data) != size or sha256(data) != digest:
            problems.append(f"{name} is {sha256(data)} of {len(data)} bytes, not {digest} of {size}")
        found[name] = data
    if problems:
        raise Refused("; ".join(problems))
    return found


def folder_page(template, version, files):
    """The README of the folder: the template with its version and its table of files."""
    rows = [f"| `{name}` | {size:,} | `{digest}` |" for name, (digest, size) in sorted(files.items())]
    text = template.replace("{{version}}", version).replace(
        "{{files}}", "\n".join(["| File | Bytes | SHA-256 |", "|---|---:|---|", *rows]))
    if "{{" in text:
        raise Refused("the folder page keeps a field that nothing fills")
    return text


def stage_files(out, version):
    out = pathlib.Path(out)
    if out.exists() and any(out.iterdir()):
        raise Refused(f"{out} is not empty")
    base, files = recorded_files(version)
    page = folder_page(FOLDER_PAGE.read_text(), version, files)
    found = fetch_files(base, files)
    out.mkdir(parents=True, exist_ok=True)
    for name, data in found.items():
        (out / name).write_bytes(data)
    (out / "README.md").write_text(page)
    print(f"ok    {out} holds the {len(found)} files of release {version} and a README.md")


def check_files(base, version):
    _, files = recorded_files(version)
    found = fetch_files(base, files)
    print(f"ok    {base} serves the {len(found)} files of release {version}, byte for byte")


# ---- repository

def git(*arguments, signed_out=False, cwd=None, capture=True):
    """Git; signed out it reads no configuration of the user, so no stored credential answers."""
    environment = dict(os.environ)
    if signed_out:
        environment.update(GIT_TERMINAL_PROMPT="0", GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM="1",
                           GIT_ASKPASS="true", SSH_ASKPASS="true")
    for name in ("GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"):
        environment.pop(name, None)
    done = subprocess.run(["git", *arguments], cwd=cwd, env=environment, text=True,
                          stdout=subprocess.PIPE if capture else None,
                          stderr=subprocess.PIPE if capture else None)
    if done.returncode:
        raise Refused(f"git {arguments[0]} failed: {(done.stderr or '').strip() or 'see above'}")
    return done.stdout or ""


def refs(url):
    """{ref: object} of the branches and tags of a public repository, read signed out."""
    lines = git("ls-remote", "--heads", "--tags", "--refs", url, signed_out=True, cwd=tempfile.gettempdir())
    return dict(reversed(line.split("\t")) for line in lines.splitlines())


def selected(every):
    return {name: value for name, value in every.items()
            if name == "refs/heads/main" or name.startswith("refs/tags/")}


def compare_refs(wanted, mirror):
    """Every way the mirror departs from the selected refs of GitHub."""
    problems = [f"{name} is {mirror.get(name, 'absent')}, not {value}"
                for name, value in sorted(wanted.items()) if mirror.get(name) != value]
    return problems + [f"{name} is not a ref this script sends" for name in sorted(set(mirror) - set(wanted))]


def mirror_repository(target, check_only, source=GITHUB):
    wanted = selected(refs(source))
    if "refs/heads/main" not in wanted or len(wanted) < 2:
        raise Refused(f"{source} shows no main branch or no tag")
    if not check_only:
        with tempfile.TemporaryDirectory() as folder:
            git("init", "--quiet", "--bare", folder)
            if git("rev-parse", "--is-shallow-repository", cwd=ROOT).strip() == "false":
                # The objects this checkout already has are read in place; the rest is downloaded.
                objects = pathlib.Path(git("rev-parse", "--path-format=absolute", "--git-common-dir",
                                           cwd=ROOT).strip()) / "objects"
                (pathlib.Path(folder) / "objects/info/alternates").write_text(f"{objects}\n")
            git("fetch", "--quiet", "--no-tags", source, *(f"{name}:{name}" for name in sorted(wanted)),
                cwd=folder, signed_out=True)
            local = dict(reversed(line.split(" ")) for line in
                         git("for-each-ref", "--format=%(objectname) %(refname)", cwd=folder).splitlines())
            if local != wanted:
                raise Refused("GitHub changed during the copy: run the command again")
            git("push", target, *(f"{name}:{name}" for name in sorted(wanted)), cwd=folder, capture=False)
    problems = compare_refs(wanted, refs(target))
    if problems:
        raise Refused("; ".join(problems))
    print(f"ok    {target} holds main at {wanted['refs/heads/main']} and {len(wanted) - 1} tags, "
          "as GitHub does")


# ---- self-test

def self_test():
    """The rules that compare, on records made here: no network, no oras."""
    failures = []

    def case(name, passed):
        if not passed:
            failures.append(name)

    def refuses(name, needle, call, *arguments):
        try:
            call(*arguments)
        except Refused as error:
            case(f"{name}: {error}", needle in str(error))
        else:
            failures.append(f"{name}: accepted")

    layer, config = b"layer", b"{}"
    manifest = json.dumps({"config": {"digest": f"sha256:{sha256(config)}", "size": 2},
                           "layers": [{"digest": f"sha256:{sha256(layer)}", "size": 5}]}).encode()
    listing = json.dumps({"manifests": [{"digest": f"sha256:{sha256(manifest)}",
                                         "platform": {"os": "linux", "architecture": "amd64"}}]}).encode()
    index = f"sha256:{sha256(listing)}"

    class Mirror:
        """A registry that answers from a dictionary."""

        def __init__(self, tag=index, **changed):
            self.named = tag
            self.content = {index: listing, f"sha256:{sha256(manifest)}": manifest}
            self.sizes = {f"sha256:{sha256(config)}": 2, f"sha256:{sha256(layer)}": 5}
            self.content.update(changed.get("content", {}))
            self.sizes.update(changed.get("sizes", {}))

        def tag(self, reference):
            return self.named

        def read(self, *arguments):
            digest = arguments[-1].split("@")[1]
            if arguments[0] == "manifest":
                return self.content[digest]
            return json.dumps({"digest": digest, "size": self.sizes[digest]}).encode()

    case("an equal image", compare_image(Mirror(), "r/x", "1.2.3", index) == (["linux/amd64"], 2))
    refuses("a tag that names another image", "is sha256:0", compare_image,
            Mirror(tag="sha256:" + "0" * 64), "r/x", "1.2.3", index)
    refuses("no tag", "is absent", compare_image, Mirror(tag=None), "r/x", "1.2.3", index)
    refuses("an index with other bytes", "the index is", compare_image,
            Mirror(content={index: listing + b" "}), "r/x", "1.2.3", index)
    refuses("a manifest with other bytes", "a manifest is", compare_image,
            Mirror(content={f"sha256:{sha256(manifest)}": manifest + b" "}), "r/x", "1.2.3", index)
    refuses("a layer of another size", "for the layer", compare_image,
            Mirror(sizes={f"sha256:{sha256(layer)}": 6}), "r/x", "1.2.3", index)

    with tempfile.TemporaryDirectory() as box:
        base = pathlib.Path(box).as_uri()
        (pathlib.Path(box) / "a.zip").write_bytes(b"release")
        good = {"a.zip": (sha256(b"release"), 7)}
        case("equal files", fetch_files(base, good) == {"a.zip": b"release"})
        refuses("a file with other bytes", "a.zip is", fetch_files, base, {"a.zip": (sha256(b"other"), 7)})
        refuses("a missing file", "does not answer", fetch_files, base, {**good, "b.zip": good["a.zip"]})
        refuses("a folder in use", "is not empty", stage_files, box, "0.0.0")
    page = folder_page("v{{version}}\n{{files}}\n", "1.2.3", {"a.zip": ("ab", 1234)})
    case("the folder page", page.startswith("v1.2.3\n| File") and "| `a.zip` | 1,234 | `ab` |" in page)
    refuses("a field nothing fills", "nothing fills", folder_page, "{{other}}", "1.2.3", {})
    case("the committed folder page", "{{version}}" in FOLDER_PAGE.read_text()
         and "{{" not in folder_page(FOLDER_PAGE.read_text(), "1.2.3", {}))

    every = {"refs/heads/main": "a", "refs/heads/feat/x": "b", "refs/tags/v1.2.3": "c"}
    wanted = selected(every)
    case("the refs sent", wanted == {"refs/heads/main": "a", "refs/tags/v1.2.3": "c"})
    case("equal refs", compare_refs(wanted, dict(wanted)) == [])
    case("a moved tag", compare_refs(wanted, {**wanted, "refs/tags/v1.2.3": "z"})
         == ["refs/tags/v1.2.3 is z, not c"])
    case("a missing tag", compare_refs(wanted, {"refs/heads/main": "a"}) == ["refs/tags/v1.2.3 is absent, not c"])
    case("a ref of its own", compare_refs(wanted, {**wanted, "refs/heads/own": "y"})
         == ["refs/heads/own is not a ref this script sends"])

    version = newest_version()
    case("the newest image record", DIGEST.match(recorded_image(version)[1]))
    case("the newest release record", len(recorded_files(version)[1]) == 9)
    for failure in failures:
        print(f"FAIL  {failure}")
    print(f"self-test: {'failed' if failures else 'ok'} (6 images, 3 file sets, 5 ref sets, 2 records)")
    return 1 if failures else 0


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--self-test", action="store_true")
    commands = parser.add_subparsers(dest="command")
    image = commands.add_parser("image")
    image.add_argument("--to", required=True, metavar="REGISTRY/PATH")
    image.add_argument("--version", default=None)
    image.add_argument("--check", action="store_true", help="compare only, write nothing")
    files = commands.add_parser("files")
    files.add_argument("--version", default=None)
    way = files.add_mutually_exclusive_group(required=True)
    way.add_argument("--out", metavar="DIR")
    way.add_argument("--check", metavar="BASE_URL")
    repository = commands.add_parser("repository")
    repository.add_argument("--to", required=True, metavar="GIT_URL")
    repository.add_argument("--check", action="store_true", help="compare only, write nothing")
    options = parser.parse_args()
    if options.self_test:
        return self_test()
    if options.command is None:
        parser.error("name a command, or --self-test")
    try:
        if options.command == "image":
            mirror_image(options.to, options.version or newest_version(), options.check)
        elif options.command == "files" and options.out:
            stage_files(options.out, options.version or newest_version())
        elif options.command == "files":
            check_files(options.check, options.version or newest_version())
        else:
            mirror_repository(options.to, options.check)
    except Refused as error:
        print(f"FAIL  {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
