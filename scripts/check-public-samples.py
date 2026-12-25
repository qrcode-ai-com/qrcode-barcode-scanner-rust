#!/usr/bin/env python3
"""Refuse a bare test code where a reader looks: the pages show and share the photographed scenes.

  check-public-samples.py              every tracked text and picture; exit 1 with one line per problem

The pictures of fixtures/ are test material: most are a black code on a white square. They stay in
the tests and in the commands of a checkout. A page, a README, a listing, a demo or a notebook gives
its reader a picture of docs/assets/scenes/ instead, such as parcel.jpg, whose label holds the QR
code https://qrc-ai.com/76xMa and the Code 128 barcode STOCK-4827. So this program refuses:

  1. a link or an image, in any tracked text outside the tests, that leads to a picture of fixtures/;
  2. a picture that a demo or a package ships and that is the same file as one of fixtures/.

ALLOWED names what must keep such a link, with the reason. An entry that no longer matches anything
is refused too, so the list only shrinks. Python 3 standard library only.
"""
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
PICTURE = r"fixtures/[^\s\"'()<>\[\]`]+?\.(?:png|jpe?g|gif|webp|bmp|svg)"
LINKS = (
    # an address of this repository, on GitHub or on a mirror of its files
    re.compile(r"https?://[^\s\"'()<>\[\]`]*qrcode-barcode-scanner[^\s\"'()<>\[\]`]*/" + PICTURE),
    # a Markdown link or image, and an HTML attribute
    re.compile(r"\]\((?!https?:)[^\s()]*" + PICTURE),
    re.compile(r"(?:src|srcset|href)=[\"'](?!https?:)[^\"']*" + PICTURE),
)
TEXTS = {".md", ".mdx", ".html", ".htm", ".txt", ".rst", ".ipynb", ".json", ".xml", ".yml", ".yaml", ".toml",
         ".py", ".js", ".mjs", ".ts", ".tsx", ".jsx", ".vue", ".svelte", ".css", ".svg", ".dart", ".php", ".ps1",
         ".sh", ".nuspec", ".template", ".tmpl"}
PICTURES = {".png", ".jpg", ".jpeg", ".gif", ".webp", ".bmp"}
# parts of a path that say the file belongs to the tests, not to a reader
TESTS = {"fixtures", "test", "tests", "testdata", "test_images", "check", "consumer", "consumers", "acceptance", "spec", "bench",
         "fuzz", "android-test", "androidtest"}
ALLOWED = {}


def tracked(root):
    """Each tracked file: its path and its Git blob."""
    out = subprocess.run(["git", "-C", str(root), "ls-files", "-s", "-z"], check=True, capture_output=True).stdout
    for row in out.decode().split("\0"):
        if row:
            facts, path = row.split("\t", 1)
            mode, blob, _ = facts.split()
            if mode != "120000":
                yield path, blob


def is_test(path):
    parts = path.lower().split("/")
    name = parts[-1]
    return bool(TESTS & set(parts[:-1])) or re.search(r"(^|[._-])(test|spec|verify|acceptance)s?([._-]|$)", name) is not None


def problems(files, read, allowed=ALLOWED):
    """FILES is a list of (path, blob); READ gives the text of a path."""
    bare = {blob: path for path, blob in files if path.startswith("fixtures/") and pathlib.PurePath(path).suffix.lower() in PICTURES}
    found, used = [], set()
    for path, blob in files:
        if is_test(path):
            continue
        suffix = pathlib.PurePath(path).suffix.lower()
        if suffix in PICTURES and blob in bare:
            row = f"{path} is the test picture {bare[blob]}"
        elif suffix in TEXTS:
            hits = [(number, hit.group(0)) for number, line in enumerate(read(path).splitlines(), 1)
                    for pattern in LINKS for hit in [pattern.search(line)] if hit]
            if not hits:
                continue
            row = f"{path}:{hits[0][0]} gives its reader a test picture: {hits[0][1][-90:]}"
        else:
            continue
        if path in allowed:
            used.add(path)
        else:
            found.append(row)
    found += [f"ALLOWED names {path}, which has no such link any more" for path in sorted(set(allowed) - used)]
    return found


def main():
    files = list(tracked(ROOT))
    found = problems(files, lambda path: (ROOT / path).read_text(encoding="utf-8", errors="replace"))
    for row in found:
        print(row)
    print(f"{len(files)} tracked files, {len(found)} problems")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
