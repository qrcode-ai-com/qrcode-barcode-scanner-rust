#!/usr/bin/env python3
"""Refuse a bare test code where a reader looks: the pages show and share our sample pictures.

  check-public-samples.py              every tracked text and picture; exit 1 with one line per problem

The pictures of fixtures/ are test material: most are a black code on a white square. They stay in
the tests and in the commands of a checkout. A page, a README, a listing, a demo or a notebook gives
its reader a picture of docs/assets/scenes/ instead, such as parcel.jpg, whose label holds the QR
code https://qrc-ai.com/76xMa and the Code 128 barcode STOCK-4827. So this program refuses:

  1. a link or an image, in any tracked text outside the tests, that leads to a picture of fixtures/;
  2. a picture that a demo or a package ships and that is the same file as one of fixtures/;
  3. the word for a photo, in any language, in a link to one of our pictures or in its description.
     They are drawn, so a page calls them a picture or a sample picture. "Photo" stays the word for
     what the reader takes or chooses: such a sentence has no link to our pictures, and is not read;
  4. the same word in the texts of the demos, of the notebooks and of the scenes themselves. They
     speak of our pictures without a link, so OWN_TEXTS names the parts that speak of the reader's
     photo, and every other part is read.

ALLOWED names what must keep such a link, with the reason. An entry that no longer matches anything
is refused too, so the list only shrinks. Python 3 standard library only.
"""
import json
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
# a link to one of our pictures, or to a page that shows them: what it says is its last group
OURS = r"(?:assets/(?:[\w-]+/)*?(?:scenes|readme|brand|actions|samples)/|(?:^|/)scenes/|/report\.webp|#first-scan)"
SAID = (
    re.compile(r"\[((?:[^\[\]]|\[[^\[\]]*\])*)\]\(([^\s()]+)\)"),
    re.compile(r"<a\b[^>]*?href=\\?[\"'](?P<to>[^\"']*)[\"'][^>]*>(?P<says>.*?)</a>"),
    re.compile(r"<img\b(?=[^>]*?src=\\?[\"'](?P<to>[^\"']*))(?=[^>]*?alt=\\?\"(?P<says>[^\"]*))[^>]*>"),
)
# Vietnamese says "ảnh" for a picture and for a photo, so only "ảnh chụp", a picture taken, is here. A camera and
# Photoshop are not photos. The last row holds the ways to say that a picture was shot rather than drawn.
PHOTO = re.compile(
    r"photo(?!shop)|(?<![^\W\d_])fot(?!ocopi|ocam|ogram)[^\W\d_]|(?<=[^\W\d_])foto(?!copi|cam|gram)|ljósm|valokuv|nuotrauk"
    r"|zdję|(?<![^\W\d_])poz(?:a|e|ă|ei|ele)(?![^\W\d_])|снимк|фото(?!шоп|камер)|φωτογρ|צילום(?! מסך)|צילומי(?! מסך)|फ़ोटो|फ\u093cोटो"
    r"|fénykép(?!ez(?!ett))|תצלום(?! מסך)|світлин|ảnh chụp(?! màn)|புகைப்பட|ภาพถ่าย|รูปถ่าย|写真|사진|照片|相片"
    r"|مصوَّر|сниман|kuvattu|snimljen|çekilmiş|ली गई तस्वीर|எடுக்கப்பட்ட|撮影した|撮った|촬영한|俯拍|拍摄的|拍攝的", re.IGNORECASE)
SCREENSHOT = re.compile(r"(?:екранн\w+|экрана?|екрана?)\s+снимк\w*|снимк\w*\s+экрана", re.IGNORECASE)
# the texts that speak of our pictures without a link, and the parts of each that speak of the reader's photo
OWN_TEXTS = (
    (re.compile(r"examples/web-vite/texts/[\w-]+\.json"),
     ("/meta/title", "/meta/description", "/meta/share", "/meta/features/", "/intro/title", "/how/", "/questions/",
      "/script/next/closer")),
    (re.compile(r"examples/streamlit/texts/[\w-]+\.json"), ("/tab_title", "/nothing_help")),
    (re.compile(r"examples/notebooks/texts/[\w-]+\.md"), ("/scan-title", "/outcomes-title")),
    (re.compile(r"docs/assets/scenes/(?:[\w-]+/)?scenes\.json"), ()),
)
TEXTS = {".md", ".mdx", ".html", ".htm", ".txt", ".rst", ".ipynb", ".json", ".xml", ".yml", ".yaml", ".toml",
         ".py", ".js", ".mjs", ".ts", ".tsx", ".jsx", ".vue", ".svelte", ".css", ".svg", ".dart", ".php", ".ps1",
         ".sh", ".nuspec", ".template", ".tmpl"}
PICTURES = {".png", ".jpg", ".jpeg", ".gif", ".webp", ".bmp"}
# parts of a path that say the file belongs to the tests, not to a reader
TESTS = {"fixtures", "test", "tests", "testdata", "test_images", "check", "consumer", "consumers", "acceptance", "spec", "bench",
         "fuzz", "android-test", "androidtest"}
TEMPLATE = "integrations/n8n/template/built-in-nodes/"
ALLOWED = {
    TEMPLATE + "packed-order-check.json": "the exact file given to the n8n library: its words change with its next version",
    TEMPLATE + "LISTING.md": "it quotes that file and names its SHA-256, so the two change together",
}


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


def photos(line):
    """What LINE says of our pictures with the word for a photo."""
    for pattern in SAID:
        for hit in pattern.finditer(line):
            says, to = (hit["says"], hit["to"]) if "says" in pattern.groupindex else hit.groups()
            if re.search(OURS, to) and PHOTO.search(SCREENSHOT.sub("", says)):
                yield says


def parts(value, name=""):
    """Each text of a JSON value or of a notebook's Markdown file: its place, such as /pictures/parcel/name, and its words."""
    if isinstance(value, str):
        yield name, value
    elif isinstance(value, (dict, list)):
        for key, item in value.items() if isinstance(value, dict) else enumerate(value):
            yield from parts(item, f"{name}/{key}")


def own_photos(path, text):
    """The parts of a text of ours that call one of our pictures a photo; none for any other file."""
    for files, reader in OWN_TEXTS:
        if files.fullmatch(path):
            if path.endswith(".json"):
                value = json.loads(text)
            else:
                pieces = re.split(r"<!-- cell: ([a-z-]+) -->\n", text)
                value = {"words": pieces[0].splitlines(), **dict(zip(pieces[1::2], pieces[2::2]))}
            for name, says in parts(value):
                found = PHOTO.search(SCREENSHOT.sub("", says))
                if found and not name.startswith(reader):
                    yield name, says[max(0, found.start() - 30):].strip().split("\n")[0]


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
            text = read(path)
            lines = list(enumerate(text.splitlines(), 1))
            hits = [(number, hit.group(0)) for number, line in lines
                    for pattern in LINKS for hit in [pattern.search(line)] if hit]
            said = [(f":{number}", says) for number, line in lines for says in photos(line)]
            said += [(f" {name}", says) for name, says in own_photos(path, text)]
            if hits:
                row = f"{path}:{hits[0][0]} gives its reader a test picture: {hits[0][1][-90:]}"
            elif said:
                row = f"{path}{said[0][0]} calls our picture a photo ({len(said)} in this file): {said[0][1][:90]}"
            else:
                continue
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
