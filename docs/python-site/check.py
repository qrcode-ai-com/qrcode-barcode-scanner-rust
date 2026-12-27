#!/usr/bin/env python3
"""Run every example of the Python documentation site and compare its exact output, in seven languages.

Each page is one session: its blocks run in order, in a new folder, and share their variables.
  sh      `python -m pip install` of the scanner, with or without its version, and of Pillow, or
          `curl` of a picture of docs/assets on main; it is copied from this checkout, or really
          downloaded with --network. A CI run asks for its own commit ($GITHUB_SHA) instead of main,
          so a pull request can show a picture that main does not hold yet, and link its folder
  python  executed; the text block that follows is its exact output
  text    the output of the python block before it
Any other block is refused, so no example can stay outside this check. So is an <img> tag outside
index.md: each page is a folder of the site, where its address would lead nowhere. Use {image}.

A translation, such as fr/limits.md, holds the headings, the examples, the pictures, the films and the
tables of limits.md, in the same order. The player of a film speaks its language and shows its subtitles.
Its Python is the same but for the comments, so it runs again only when it shows another output: that of
a photo translated in docs/assets/scenes/<language>/. The line `english:` at the top of a translation
names the state of the English page it says; when that page changes, this program lists the translations
left behind. A new version of the package is not a change of the page.

    check.py --clean        give each page a new environment that holds only what the page installs,
                            at the versions of requirements-examples.txt
    check.py                run the pages with the packages of this environment
    check.py --network      also download each sample and request every link
    check.py --translated fr/limits.md
                            say that this translation holds the last change of its English page
    check.py --built DIR    compare the languages built in DIR/<language>/latest: the same anchors, each
                            page leading to its translations, no English word left around the text
    check.py --self-test    a wrong output, an unknown block, a lost picture, a missing link and a
                            translation that lacks something are refused
"""
import argparse
import ast
import contextlib
import copy
import functools
import hashlib
import io
import json
import os
import pathlib
import re
import shlex
import subprocess
import sys
import tempfile
import tomllib
import urllib.request
import venv

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
SITE = "https://qrcode-ai.com/en-US/"
TARGETS = [SITE.rstrip("/")] + [SITE + path for path in (
    "qr-code-scanner", "barcode-scanner", "qr-code-generator", "barcode-generator",
    "qr-code-generator/link", "barcode-generator/code-128", "qr-code-scanner/app",
    "barcode-scanner/app", "qr-code-scanner/sdk/python", "barcode-scanner/sdk/python")]
LANGUAGES = tomllib.loads((HERE / "languages.toml").read_text(encoding="utf-8"))
PIP = ["python", "-m", "pip", "install"]
VERSIONS = HERE / "requirements-examples.txt"
# A photographed scene or object of main, never a bare code of fixtures/. A published picture keeps its
# bytes: another picture takes a new name.
SAMPLE = re.compile(r"(https://raw\.githubusercontent\.com/qrcode-ai-com/qrcode-barcode-scanner-rust/)main/"
                    r"(docs/assets/(?:scenes(?:/[a-z-]+)?|samples|readme/objects)/[\w-]+\.jpg)$")
FENCE = re.compile(r"^(`{3,})([^\n`]*)\n(.*?)^\1[ \t]*$", re.M | re.S)
PLAYER = re.compile(r'<iframe [^>]*src="https://www\.youtube-nocookie\.com/embed/([\w-]{11})\?([^"]*)"')


class Refused(Exception):
    """An example or a link that does not hold."""


def pages(code="en"):
    """The pages of a language: name -> text."""
    folder = HERE if code == "en" else HERE / code
    return {path.name: path.read_text(encoding="utf-8") for path in sorted(folder.glob("*.md")) if path.name != "LISTING.md"}


@functools.cache
def fetch(url):
    request = urllib.request.Request(url, headers={"User-Agent": "python-site-check"})
    with urllib.request.urlopen(request, timeout=60) as answer:
        return answer.read()


def commands(body):
    return [shlex.split(line) for line in body.replace("\\\n", " ").strip().splitlines()]


def blocks_of(text):
    return [(m[2].strip(), m[3]) for m in FENCE.finditer(text) if not m[2].startswith("{")]


def headings(text):
    """The level and the words of each heading of a page."""
    return [(len(marks), title.strip()) for marks, title in re.findall(r"^(#{1,6}) (.+)$", FENCE.sub("", text), re.M)]


def edition(text):
    """A short name for one state of an English page, whatever the version of the package it shows."""
    return hashlib.sha256(re.sub(r"\d+\.\d+\.\d+", "x", text).encode()).hexdigest()[:12]


def shape(text):
    """What a translation holds as many times as its English page, and the pages it leads to."""
    return {
        "headings": [level for level, _ in headings(text)],
        "pictures": len(re.findall(r"^```\{image\}|<img ", text, re.M)),
        "films": [film for film, _ in PLAYER.findall(text)],
        "table rows": len(re.findall(r"^\|", text, re.M)),
        "notes": len(re.findall(r"^:::\{\w+\}", text, re.M)),
        "links to other pages": sorted(set(re.findall(r"\]\(([\w-]+\.md)\)", text))),
        "examples": [kind for kind, _ in blocks_of(text)],
    }


def plain(kind, body, code=None):
    """An example without what a translation may change: a comment, and the photo of its language."""
    return ast.dump(ast.parse(body)) if kind == "python" else body.replace(f"/scenes/{code}/", "/scenes/")


def differences(name, english, text, code):
    """What keeps a page from being the translation of its English page."""
    mine, theirs = shape(text), shape(english)
    found = [f"{key}: {mine[key]}, in English {theirs[key]}" for key in theirs if mine[key] != theirs[key]]
    if mine["examples"] == theirs["examples"]:
        for number, ((kind, body), (_, original)) in enumerate(zip(blocks_of(text), blocks_of(english)), 1):
            if kind != "text" and plain(kind, body, code) != plain(kind, original):
                found.append(f"example {number} is not the one of the English page")
            for photo in re.findall(r"/scenes/([\w-]+\.jpg)", body):
                if (ROOT / "docs/assets/scenes" / code / photo).exists():
                    found.append(f"example {number} scans the English {photo}: use docs/assets/scenes/{code}/{photo}")
    site = f"https://qrcode-ai.com/{LANGUAGES[code]['region']}"
    found += [f"links another language: {url}" for url in links_of(text)
              if url.startswith("https://qrcode-ai.com") and not re.match(re.escape(site) + r"(?:[/?#]|$)", url)]
    lang = LANGUAGES[code]["lang"]
    found += [f"plays the film {film} without its words in {lang}" for film, options in PLAYER.findall(text)
              if options.split("&amp;") != [f"hl={lang}", f"cc_lang_pref={lang}", "cc_load_policy=1"]]
    recorded = re.search(r"^english: (\w+)$", text, re.M)
    if not recorded or recorded[1] != edition(english):
        found.append(f"is behind the English {name}: translate its last change, then run check.py --translated {code}/{name}")
    return [f"{code}/{name} {problem}" for problem in found]


def check_translations(texts):
    """TEXTS holds the pages of each language. Refuse a page that is missing, differs or is behind."""
    english, found = texts["en"], []
    for code in LANGUAGES:
        if code != "en":
            found += [f"{code}/{name} is missing" for name in english if name not in texts[code]]
            found += [f"{code}/{name} has no English page" for name in texts[code] if name not in english]
            found += [problem for name in english if name in texts[code]
                      for problem in differences(name, english[name], texts[code][name], code)]
            index = links_of(texts[code].get("index.md", ""))
            found += [f"{code}/index.md does not link {url}" for url in targets(code) if url not in index]
    if found:
        raise Refused("the translations do not say what the English pages say\n  " + "\n  ".join(found))


def translated(paths):
    """Write in each translation of PATHS the state of the English page it now says."""
    for path in map(pathlib.PurePosixPath, paths):
        page = HERE / path
        if path.parent.name not in LANGUAGES or not page.is_file():
            raise Refused(f"{path} is not a translation, such as fr/limits.md")
        state = edition((HERE / path.name).read_text(encoding="utf-8"))
        text, count = re.subn(r"^english: \w+$", f"english: {state}", page.read_text(encoding="utf-8"), count=1, flags=re.M)
        if not count:
            raise Refused(f"{path} has no line `english: {state}` at its top")
        page.write_text(text, encoding="utf-8")
        print(f"{path}: english: {state}")


def shell(name, body, folder, version, network):
    allowed = {"--only-binary=:all:", "qrcode-barcode-scanner", f"qrcode-barcode-scanner=={version}", "pillow"}
    for words in commands(body):
        line = shlex.join(words)
        if words[:4] == PIP:
            if not words[4:] or not set(words[4:]) <= allowed:
                raise Refused(f"{name}: {line!r} installs something else than qrcode-barcode-scanner {version}")
        elif words[:3] == ["curl", "-fsSL", "-o"] and len(words) == 5 and SAMPLE.match(words[4]):
            base, path = SAMPLE.match(words[4]).groups()
            data = (ROOT / path).read_bytes()
            address = f"{base}{os.environ.get('GITHUB_SHA', 'main')}/{path}"
            if network and hashlib.sha256(fetch(address)).digest() != hashlib.sha256(data).digest():
                raise Refused(f"{name}: {words[4]} is not the file of this repository")
            (folder / pathlib.PurePath(words[3]).name).write_bytes(data)
        else:
            raise Refused(f"{name}: this command is not checked: {line!r}")


def run_page(name, text, version, network=False):
    """Run the blocks of one page. Returns how many python blocks ran."""
    if name != "index.md" and "<img" in FENCE.sub("", text):
        raise Refused(f"{name}: an <img> tag, whose picture is lost on this page: use {{image}}")
    blocks = blocks_of(text)
    count, scope, before = 0, {"__name__": "__main__"}, os.getcwd()
    with tempfile.TemporaryDirectory() as temporary:
        os.chdir(temporary)
        try:
            for index, (kind, body) in enumerate(blocks):
                if kind == "sh":
                    shell(name, body, pathlib.Path(temporary), version, network)
                elif kind == "python":
                    printed = io.StringIO()
                    with contextlib.redirect_stdout(printed):
                        exec(compile(body, f"{name} block {index + 1}", "exec"), scope)
                    follows = blocks[index + 1] if index + 1 < len(blocks) else ("", "")
                    expected = follows[1] if follows[0] == "text" else ""
                    if printed.getvalue() != expected:
                        raise Refused(f"{name}, block {index + 1} printed:\n{printed.getvalue()}"
                                      f"the page says:\n{expected}")
                    count += 1
                elif kind != "text" or not index or blocks[index - 1][0] != "python":
                    raise Refused(f"{name}: a {kind or 'bare'} block is not checked")
        finally:
            os.chdir(before)
    return count


@contextlib.contextmanager
def scanned_once():
    """Keep each report, so that a translation scans again only a picture or an option that is new."""
    import qrcode_barcode_scanner
    kept, scan = {}, qrcode_barcode_scanner.scan

    def once(data, *args, **options):
        key = hashlib.sha256(data).digest(), repr((args, sorted(options.items())))
        if key not in kept:
            kept[key] = scan(data, *args, **options)
        return copy.deepcopy(kept[key])
    qrcode_barcode_scanner.scan = once
    try:
        yield
    finally:
        qrcode_barcode_scanner.scan = scan


def run_languages(name, texts, version, network):
    """Run the examples of a page, then those of its translations that show something else."""
    count = run_page(name, texts["en"][name], version, network)
    again = []
    for code in LANGUAGES:
        shown = [(kind, plain(kind, body)) for kind, body in blocks_of(texts[code][name])]
        if shown != [(kind, plain(kind, body)) for kind, body in blocks_of(texts["en"][name])]:
            run_page(f"{code}/{name}", texts[code][name], version, network)
            again.append(code)
    print(f"{name}: {count} examples gave their exact output with {version}"
          + (f", and again with the photos of {', '.join(again)}" if again else ""), flush=True)


def run_clean(name, text, network):
    """Run one page in a new environment, with only the packages its own commands install."""
    installs = [words[4:] for kind, body in blocks_of(text) if kind == "sh"
                for words in commands(body) if words[:4] == PIP]
    if not installs:
        raise Refused(f"{name} does not say what to install")
    with tempfile.TemporaryDirectory() as temporary:
        venv.create(temporary, with_pip=True)
        python = pathlib.Path(temporary, "Scripts/python.exe" if os.name == "nt" else "bin/python")
        for packages in installs:
            subprocess.run([python, "-m", "pip", "install", "--quiet", "--disable-pip-version-check",
                            "--only-binary=:all:", "--constraint", VERSIONS, *packages], check=True)
        if subprocess.run([python, __file__, "--page", name, *(["--network"] if network else [])]).returncode:
            raise Refused(f"{name} does not run with only what it installs")


def links_of(text):
    return re.findall(r"\]\((https://[^)\s]+)\)", FENCE.sub("", text))


def targets(code):
    """The pages of QR Code AI that the first page of a translation links: the nine of
    scripts/site-pages.json in its language, and the two guides for Python."""
    nine = json.loads((ROOT / "scripts/site-pages.json").read_text(encoding="utf-8"))["languages"][LANGUAGES[code]["region"]]
    return [*nine.values(), nine["qr_scanner"] + "/sdk/python", nine["bc_scanner"] + "/sdk/python"]


def check_targets(text):
    missing = [url for url in TARGETS if url not in links_of(text)]
    if missing:
        raise Refused("index.md does not link " + ", ".join(missing))


def check_built(folder):
    """Compare the languages as they are served, in FOLDER/<language>/latest."""
    root = os.environ.get("PYTHON_SITE_ROOT", "https://qrcode-barcode-scanner.readthedocs.io/")
    found, listed = [], {}
    for name in pages():
        page = "" if name == "index.md" else name.removesuffix(".md") + "/"
        built = {code: (folder / code / "latest" / page / "index.html").read_text(encoding="utf-8") for code in LANGUAGES}
        address = {code: f"{root}{code}/latest/{page}" for code in LANGUAGES}
        expected = {row["lang"]: address[code] for code, row in LANGUAGES.items()} | {"x-default": address["en"]}
        for code, text in built.items():
            def one(pattern):
                return (re.findall(pattern, text) or [""])[0]
            row = LANGUAGES[code]
            listed[address[code]] = expected
            menu = one(r'(?s)<nav class="languages".*?</nav>')
            head = {key: one(pattern) for key, pattern in {
                "title": r"<title>(.*?)</title>", "description": r'property="og:description" content="([^"]*)"',
                "preview": r'property="og:image:alt" content="([^"]*)"'}.items()}
            tests = {
                "the language of the page": one(r'<html [^>]*lang="([^"]+)"') == row["lang"],
                "its own address": f'<link rel="canonical" href="{address[code]}"' in text,
                "the alternates": dict(re.findall(r'<link rel="alternate" hreflang="([^"]+)" href="([^"]+)"', text)) == expected,
                "the menu": dict(re.findall(r'<a href="([^"]+)" hreflang="([^"]+)"', menu)) == {
                    url: lang for lang, url in expected.items() if lang not in (row["lang"], "x-default")}
                    and all(f">{other['name']}<" in menu for other in LANGUAGES.values()),
                "the anchors": re.findall(r'<section id="([^"]+)"', text) == re.findall(r'<section id="([^"]+)"', built["en"]),
                "a title and a description": all(head.values()),
            }
            if code != "en":
                tests["a title and a description in its language"] = not any(value in built["en"] for value in head.values())
                around = re.sub(r'(?s)<article role="main".*?</article>', "", text)
                left = [word for word in [*row["words"], *row["fixed"]] if word not in {*row["words"].values(), *row["fixed"].values()}
                        and re.search(rf'[">]\s*{re.escape(word.strip())}\s*["<]', around)]
                tests[f"the words around the text: {left}"] = not left
            found += [f"{code}/{name}: {label}" for label, good in tests.items() if not good]
    sitemap = (folder / "en/latest/sitemap.xml").read_text(encoding="utf-8")
    entries = {url: dict(re.findall(r'hreflang="([^"]+)" href="([^"]+)"', links))
               for url, links in re.findall(r"(?s)<loc>(.*?)</loc>(.*?)</url>", sitemap)}
    if entries != listed:
        found.append(f"sitemap.xml: {len(entries)} pages, {len(listed)} are built, or their alternates differ")
    if found:
        raise Refused("the built languages differ\n  " + "\n  ".join(found))
    print(f"{len(listed)} pages in {len(LANGUAGES)} languages: the same anchors, each leads to the others, sitemap.xml lists them all")


def assistants():
    """The nine addresses of the Ask AI block. They turn away every automatic reader, so they are
    compared with the source of the block instead of being requested."""
    sys.path.insert(0, str(ROOT / "scripts"))
    from readme_actions import PROVIDERS
    return {base for _, _, base, _ in PROVIDERS}


def requested(links, bases):
    """The links to request. One to a file or a folder of main is asked at the commit under test."""
    commit = os.environ.get("GITHUB_SHA", "main")
    return sorted({re.sub(r"(/qrcode-barcode-scanner-rust/(?:tree|blob))/main/", rf"\1/{commit}/", url)
                   for url in links if url.split("?")[0] not in bases})


def self_test():
    good = "```python\nprint(1)\n```\n\n```text\n1\n```\n"
    assert run_page("good", good, "0.0.0") == 1
    bad = {
        "a wrong output": good.replace("text\n1", "text\n2"),
        "an output that is not shown": "```python\nprint(1)\n```\n",
        "a lost picture": '<img src="_static/a.webp">\n',
        "an unknown block": "```json\n{}\n```\n",
        "an unchecked command": "```sh\nrm -r x\n```\n",
        "another version": "```sh\npython -m pip install qrcode-barcode-scanner==0.0.1\n```\n",
        "a picture of another branch": "```sh\ncurl -fsSL -o a.jpg https://raw.githubusercontent.com/qrcode-ai-com/"
                                       "qrcode-barcode-scanner-rust/draft/docs/assets/scenes/parcel.jpg\n```\n",
        "a bare test code": "```sh\ncurl -fsSL -o a.png https://raw.githubusercontent.com/qrcode-ai-com/"
                            "qrcode-barcode-scanner-rust/main/fixtures/symbology/ean13.png\n```\n",
        "another package": "```sh\npython -m pip install qrcode-barcode-scanner other\n```\n",
    }
    for label, text in bad.items():
        try:
            run_page("bad", text, "0.0.0")
        except Refused:
            continue
        raise SystemExit(f"self-test: {label} was accepted")
    texts = {code: pages(code) for code in LANGUAGES}
    check_translations(texts)
    code = "fr"
    page = texts[code]["limits.md"]
    broken = {
        "a missing page": None,
        "a missing heading": page.replace("\n## ", "\n", 1),
        "a heading of another level": page.replace("\n## ", "\n### ", 1),
        "a missing example": FENCE.sub("", page, count=1),
        "another code": page.replace("max_dimension=1000", "max_dimension=2000"),
        "the English photo": page.replace(f"/scenes/{code}/parcel.jpg", "/scenes/parcel.jpg"),
        "a lost picture of a translation": page.replace("```{image}", "```{figure}", 1),
        "a link to another language": page.replace(f"https://qrcode-ai.com/{LANGUAGES[code]['region']}", "https://qrcode-ai.com/en-US", 1),
        "a translation left behind": re.sub(r"(?m)^english: .*$", "english: 000000000000", page),
    }
    for label, text in broken.items():
        assert text != page, label
        changed = {name: old for name, old in texts[code].items() if name != "limits.md"} | ({"limits.md": text} if text else {})
        try:
            check_translations({**texts, code: changed})
        except Refused:
            continue
        raise SystemExit(f"self-test: {label} was accepted")
    index = texts[code]["index.md"]
    films = {"a lost film": PLAYER.sub("<iframe ", index), "a film in another language": index.replace("?hl=fr&amp;", "?hl=en&amp;")}
    for label, text in films.items():
        assert text != index, label
        try:
            check_translations({**texts, code: {**texts[code], "index.md": text}})
        except Refused:
            continue
        raise SystemExit(f"self-test: {label} was accepted")
    changed = {**texts["en"], "limits.md": texts["en"]["limits.md"] + "\nOne more fact.\n"}
    try:
        check_translations({**texts, "en": changed})
    except Refused as error:
        behind = re.findall(r"(\S+)/limits\.md is behind", str(error))
        if behind != [other for other in LANGUAGES if other != "en"]:
            raise SystemExit(f"self-test: after a change of limits.md only {behind} are behind")
    else:
        raise SystemExit("self-test: a change of the English page left no translation behind")
    if edition("version 1.0.1") != edition("version 1.1.0"):
        raise SystemExit("self-test: a new version of the package leaves the translations behind")
    index = (HERE / "index.md").read_text()
    check_targets(index)
    bases = assistants()
    if {url.split("?")[0] for url in links_of(index)} & bases != bases:
        raise SystemExit("self-test: index.md does not link the nine assistants")
    other = "https://chatgpt.com.example.org/?q=a"
    if requested([*bases, next(iter(bases)) + "?q=a", other, SITE], bases) != sorted([other, SITE]):
        raise SystemExit("self-test: a link that is not an assistant was not requested")
    try:
        check_targets(index.replace(SITE + "qr-code-generator/link)", SITE + ")"))
    except Refused:
        print(f"self-test: ok ({len(bad)} refused pages, {len(broken) + len(films) + 1} refused translations, 1 refused index)")
        return
    raise SystemExit("self-test: a missing link was accepted")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--network", action="store_true")
    parser.add_argument("--clean", action="store_true")
    parser.add_argument("--page", help="run one page, such as frames.md")
    parser.add_argument("--translated", nargs="+", metavar="PAGE", help="such as fr/limits.md")
    parser.add_argument("--built", type=pathlib.Path, metavar="DIR")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    texts = {code: pages(code) for code in LANGUAGES}
    chosen = [name for name in texts["en"] if args.page in (None, name)]
    if not chosen:
        parser.error(f"no page {args.page}")
    try:
        if args.translated:
            return translated(args.translated)
        if args.built:
            return check_built(args.built)
        if args.page is None:
            check_translations(texts)
        if args.clean:
            for name in chosen:
                run_clean(name, texts["en"][name], args.network)
        else:
            import qrcode_barcode_scanner
            with scanned_once():
                for name in chosen:
                    run_languages(name, texts, qrcode_barcode_scanner.__version__, args.network)
        if args.page is None:
            check_targets(texts["en"]["index.md"])
            if args.network:
                for url in requested([url for held in texts.values() for text in held.values() for url in links_of(text)], assistants()):
                    fetch(url)
                    print("200", url)
    except Refused as error:
        raise SystemExit(f"refused: {error}")
    if args.page is None:
        print(f"{len(chosen)} pages in {len(LANGUAGES)} languages gave the exact output they show")


if __name__ == "__main__":
    main()
