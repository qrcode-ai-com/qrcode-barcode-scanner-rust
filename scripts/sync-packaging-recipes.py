#!/usr/bin/env python3
"""Write the parts of the package recipes that no release manifest holds.

  sync-packaging-recipes.py write [--archive FILE]
  sync-packaging-recipes.py check [--archive FILE]
  sync-packaging-recipes.py --self-test

`release-fanout.py render` moves the versions and the hashes of the recipes. Some package managers
also want each crate of Cargo.lock by name, and a dated changelog entry. This program writes those
from the public release that distribution/releases/pins.toml names:

  - the crate list of the MacPorts port, and Makefile.crates and distinfo of the FreeBSD port;
  - the changelog of the PPA source package, and the changelog entry of the version in the openSUSE
    and Fedora packages (earlier entries stay);
  - the date of the version in the Debian package and in the AppStream description of the AppImage.

The crates come from the Cargo.lock of the release commit, read from git, or from --archive, the
release source archive, whose SHA-256 is checked first. Every date is the time of that commit, so
the same release always gives the same files. FreeBSD also records the size of each crate file:
`write` asks static.crates.io for the crates the distinfo does not list yet, and nothing else uses
the network. `check` writes nothing and names each file that differs.

`release-fanout.py render` runs `write` itself, so a release stays one command. Stdlib and git
only. Exit 0 when the step passes, 1 when it fails, 2 for usage.
"""
import argparse
import concurrent.futures
import datetime
import hashlib
import io
import json
import pathlib
import re
import subprocess
import sys
import tarfile
import tomllib
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parents[1]
RELEASES = "distribution/releases"
NAME = "qrcode-barcode-scanner"
PORTFILE = f"distribution/macports/graphics/{NAME}/Portfile"
FREEBSD = f"distribution/freebsd/graphics/{NAME}"
PPA = "distribution/ppa/debian/changelog"
OBS = f"distribution/obs/{NAME}.changes"
RPM = f"distribution/rpm/{NAME}.spec"
DEB = "distribution/debian/build.sh"
APPDATA = f"distribution/appimage/{NAME}.appdata.xml"
FILES = (PORTFILE, f"{FREEBSD}/Makefile.crates", f"{FREEBSD}/distinfo", PPA, OBS, RPM, DEB, APPDATA)
WHO = "QR Code AI <contact@qrcode-ai.com>"
CRATE_FILE = "https://static.crates.io/crates/{name}/{name}-{version}.crate"
# Dates are written in English whatever the locale of the machine.
DAYS = ("Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun")
MONTHS = ("Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec")


class Refused(Exception):
    """An input is not the public release, or a recipe has no place for what it needs."""


def crates_of(lock):
    """The crates.io packages of a Cargo.lock, in its order: [(name, version, checksum)]."""
    found = []
    for package in tomllib.loads(lock).get("package", []):
        source = package.get("source")
        if source is None:
            continue  # a crate of the workspace
        if not source.startswith("registry+") or "checksum" not in package:
            raise Refused(f"{package['name']} {package['version']} does not come from crates.io")
        found.append((package["name"], package["version"], package["checksum"]))
    if not found:
        raise Refused("the Cargo.lock names no crate of crates.io")
    return found


def replaced(text, pattern, value, path):
    """TEXT with the one match of PATTERN replaced by VALUE."""
    result, count = re.subn(pattern, lambda _: value, text, flags=re.M | re.S)
    if count != 1:
        raise Refused(f"{path}: found {count} places for {pattern!r}, expected 1")
    return result


def sizes_in(distinfo):
    return dict(re.findall(r"^SIZE \(rust/crates/(.+)\.crate\) = (\d+)$", distinfo, re.M))


def size_of(crate):
    name, version, _ = crate
    request = urllib.request.Request(CRATE_FILE.format(name=name, version=version), method="HEAD",
                                     headers={"User-Agent": "qrcode-barcode-scanner-packaging"})
    with urllib.request.urlopen(request, timeout=60) as response:
        return response.headers["Content-Length"]


def missing_sizes(crates, distinfo):
    known = sizes_in(distinfo)
    wanted = [crate for crate in crates if f"{crate[0]}-{crate[1]}" not in known]
    with concurrent.futures.ThreadPoolExecutor(max_workers=8) as pool:
        for crate, size in zip(wanted, pool.map(size_of, wanted)):
            known[f"{crate[0]}-{crate[1]}"] = size
    return known


def rendered(files, manifest, crates, sizes):
    """The text each recipe file must have, as {path: text}."""
    version = manifest["version"]
    moment = datetime.datetime.fromtimestamp(manifest["source_date_epoch"], datetime.timezone.utc)
    day, month = DAYS[moment.weekday()], MONTHS[moment.month - 1]
    clock = f"{moment:%H:%M:%S}"
    rfc2822 = f"{day}, {moment.day:02} {month} {moment.year} {clock} +0000"
    release = f"https://github.com/qrcode-ai-com/{NAME}-rust/releases/tag/v{version}"
    archive = f"{NAME}-cli-{version}-source.tar.gz"
    asset = manifest["release"]["assets"][archive]
    result = {}

    width = max(len(name) for name, _, _ in crates)
    digits = max(len(release_of) for _, release_of, _ in crates)
    rows = " \\\n".join(f"    {name:<{width}}  {release_of:>{digits}}  {checksum}"
                        for name, release_of, checksum in crates)
    result[PORTFILE] = replaced(files[PORTFILE], r"^cargo\.crates \\\n.*\Z", f"cargo.crates \\\n{rows}\n", PORTFILE)

    names = [f"{name}-{release_of}" for name, release_of, _ in crates]
    result[f"{FREEBSD}/Makefile.crates"] = "CARGO_CRATES=\t" + " \\\n\t\t".join(names) + "\n"
    lines = [f"TIMESTAMP = {manifest['source_date_epoch']}", f"SHA256 ({archive}) = {asset['sha256']}",
             f"SIZE ({archive}) = {asset['size']}"]
    for crate, (_, _, checksum) in zip(names, crates):
        if crate not in sizes:
            raise Refused(f"{FREEBSD}/distinfo has no size for {crate}: run `sync-packaging-recipes.py write`")
        lines += [f"SHA256 (rust/crates/{crate}.crate) = {checksum}", f"SIZE (rust/crates/{crate}.crate) = {sizes[crate]}"]
    result[f"{FREEBSD}/distinfo"] = "\n".join(lines) + "\n"

    result[PPA] = (f"{NAME} ({version}-1~ppa1~ubuntu24.04.1) noble; urgency=medium\n\n"
                   f"  * Build qrscan {version} from the release source archive, with the crates of\n"
                   f"    its Cargo.lock vendored. What changed:\n    {release}\n\n -- {WHO}  {rfc2822}\n")

    entry = (f"{'-' * 67}\n{day} {month} {moment.day:2} {clock} UTC {moment.year} - {WHO}\n\n"
             f"- Update to {version}\n  {release}\n")
    changes = files[OBS]
    result[OBS] = changes if re.search(rf"^- .*\b{re.escape(version)}$", changes, re.M) else (
        entry + ("\n" + changes if changes else ""))

    spec = files[RPM]
    if not re.search(rf"^\* .* - {re.escape(version)}-\d+$", spec, re.M):
        spec = replaced(spec, r"^%changelog\n", f"%changelog\n* {day} {month} {moment.day:02} {moment.year} {WHO} - "
                        f"{version}-1\n- Package the published {version} CLI for Fedora.\n\n", RPM)
        # A new version starts at release 1 again, whatever the packaging fixes of the last one.
        spec = replaced(spec, r"^Release: +\d+%\{\?dist\}$", "Release:        1%{?dist}", RPM)
    result[RPM] = spec
    result[DEB] = replaced(files[DEB], rf"^ -- {re.escape(WHO)}  [^\n]+$", f" -- {WHO}  {rfc2822}", DEB)
    result[APPDATA] = replaced(files[APPDATA], r'<release version="[^"]+" date="[^"]+">',
                               f'<release version="{version}" date="{moment:%Y-%m-%d}">', APPDATA)
    return result


def lock_from_archive(path, manifest):
    data = pathlib.Path(path).read_bytes()
    stem = f"{NAME}-cli-{manifest['version']}-source"
    if hashlib.sha256(data).hexdigest() != manifest["release"]["assets"][f"{stem}.tar.gz"]["sha256"]:
        raise Refused(f"{path} is not {stem}.tar.gz of the release")
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as archive:
        return archive.extractfile(f"{stem}/Cargo.lock").read().decode()


def lock_from_git(root, manifest):
    shown = subprocess.run(["git", "-C", str(root), "show", f"{manifest['commit']}:Cargo.lock"],
                           capture_output=True, text=True, check=False)
    if shown.returncode:
        raise Refused(f"git has no commit {manifest['commit'][:12]} of {manifest['tag']}: fetch the tag, or pass --archive")
    return shown.stdout


def run(root, command, archive):
    engine = tomllib.loads((root / RELEASES / "pins.toml").read_text(encoding="utf-8"))["engine"]["manifest"]
    manifest = json.loads((root / RELEASES / engine).read_text(encoding="utf-8"))
    crates = crates_of(lock_from_archive(archive, manifest) if archive else lock_from_git(root, manifest))
    files = {path: (root / path).read_text(encoding="utf-8") for path in FILES}
    distinfo = files[f"{FREEBSD}/distinfo"]
    sizes = missing_sizes(crates, distinfo) if command == "write" else sizes_in(distinfo)
    wanted = rendered(files, manifest, crates, sizes)
    stale = [path for path in FILES if wanted[path] != files[path]]
    if command == "write":
        for path in stale:
            (root / path).write_text(wanted[path], encoding="utf-8")
        print(f"packaging recipes follow {manifest['tag']}: {len(crates)} crates, {len(stale)} file(s) written")
        return 0
    for path in stale:
        print(f"{path} does not follow {manifest['tag']}: run `python3 scripts/sync-packaging-recipes.py write`",
              file=sys.stderr)
    print(f"packaging recipes follow {manifest['tag']}: {len(FILES) - len(stale)} of {len(FILES)} files")
    return 1 if stale else 0


# ------------------------------------------------------------------ self-test

def self_test():
    failures = []

    def check(label, passed):
        if not passed:
            failures.append(label)

    def refused(label, action, words):
        try:
            action()
        except Refused as error:
            check(f"{label}: {error}", words in str(error))
        else:
            failures.append(f"{label}: accepted")

    lock = ('version = 4\n\n[[package]]\nname = "ours"\nversion = "0.2.0"\n\n'
            f'[[package]]\nname = "alpha"\nversion = "1.0.0"\nsource = "registry+x"\nchecksum = "{"a" * 64}"\n\n'
            f'[[package]]\nname = "beta-long"\nversion = "10.2.0"\nsource = "registry+x"\nchecksum = "{"b" * 64}"\n')
    crates = crates_of(lock)
    check("a crate of the workspace is not listed", [name for name, _, _ in crates] == ["alpha", "beta-long"])
    refused("a git dependency", lambda: crates_of(lock.replace("registry+x", "git+x", 1)), "does not come from crates.io")

    files = {path: (ROOT / path).read_text(encoding="utf-8") for path in FILES}
    manifest = {"version": "9.8.7", "tag": "v9.8.7", "source_date_epoch": 1_700_000_000, "release": {
        "assets": {f"{NAME}-cli-9.8.7-source.tar.gz": {"sha256": "c" * 64, "size": 42}}}}
    sizes = {"alpha-1.0.0": "7", "beta-long-10.2.0": "8"}
    out = rendered(files, manifest, crates, sizes)
    check("the port lists both crates, aligned", out[PORTFILE].endswith(
        f"cargo.crates \\\n    alpha       1.0.0  {'a' * 64} \\\n    beta-long  10.2.0  {'b' * 64}\n"))
    check("Makefile.crates lists both crates",
          out[f"{FREEBSD}/Makefile.crates"] == "CARGO_CRATES=\talpha-1.0.0 \\\n\t\tbeta-long-10.2.0\n")
    check("distinfo holds the archive and each crate", out[f"{FREEBSD}/distinfo"].splitlines() == [
        "TIMESTAMP = 1700000000", f"SHA256 ({NAME}-cli-9.8.7-source.tar.gz) = {'c' * 64}",
        f"SIZE ({NAME}-cli-9.8.7-source.tar.gz) = 42",
        f"SHA256 (rust/crates/alpha-1.0.0.crate) = {'a' * 64}", "SIZE (rust/crates/alpha-1.0.0.crate) = 7",
        f"SHA256 (rust/crates/beta-long-10.2.0.crate) = {'b' * 64}", "SIZE (rust/crates/beta-long-10.2.0.crate) = 8"])
    check("the PPA changelog is dated from the commit", out[PPA].endswith(f" -- {WHO}  Tue, 14 Nov 2023 22:13:20 +0000\n"))
    check("the openSUSE changelog gains one entry above the others",
          out[OBS].startswith(f"{'-' * 67}\nTue Nov 14 22:13:20 UTC 2023 - {WHO}\n\n- Update to 9.8.7\n")
          and out[OBS].endswith(files[OBS]))
    check("the Fedora changelog gains one entry above the others",
          f"%changelog\n* Tue Nov 14 2023 {WHO} - 9.8.7-1\n- Package the published 9.8.7 CLI for Fedora.\n\n* " in out[RPM])
    fixed = re.sub(r"(?m)^Release: +\d+", "Release:        3", files[RPM])
    check("a new version of the Fedora package starts at release 1", "\nRelease:        1%{?dist}\n" in
          rendered({**files, RPM: fixed}, manifest, crates, sizes)[RPM])
    check("the Debian package and the AppStream release are dated",
          f" -- {WHO}  Tue, 14 Nov 2023 22:13:20 +0000" in out[DEB]
          and '<release version="9.8.7" date="2023-11-14">' in out[APPDATA])
    check("a second run changes nothing", rendered(out, manifest, crates, sizes) == out)
    refused("a crate with no size", lambda: rendered(files, manifest, crates, {}), "has no size for alpha-1.0.0")
    refused("a port without its crate list",
            lambda: rendered({**files, PORTFILE: "name x\n"}, manifest, crates, sizes), "found 0 places")
    for failure in failures:
        print(f"SELF-TEST FAILED · {failure}", file=sys.stderr)
    print(f"self-test: {'FAILED' if failures else 'ok'} (one sample release)")
    return 1 if failures else 0


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--self-test", action="store_true")
    commands = parser.add_subparsers(dest="command")
    for name in ("write", "check"):
        commands.add_parser(name).add_argument("--archive", help="the release source archive, instead of git")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if not args.command:
        parser.print_usage(sys.stderr)
        return 2
    try:
        return run(ROOT, args.command, args.archive)
    except (Refused, OSError, KeyError) as error:
        print(f"sync-packaging-recipes: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
