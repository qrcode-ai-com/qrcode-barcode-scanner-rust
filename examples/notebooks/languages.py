#!/usr/bin/env python3
"""Build the notebook of each language from the English one and texts/<language>.md.

  python3 examples/notebooks/languages.py                    write scan-images.<language>.ipynb
  python3 examples/notebooks/languages.py --run JUPYTER_EXECUTE
                                                             write, run each one, store its outputs
  python3 examples/notebooks/languages.py --check            compare, and judge what is stored

A language's notebook holds the code cells of scan-images.ipynb, so a change of the English code
reaches every language. Only what a reader sees differs: the sample pictures of that language
(docs/assets/scenes/<language>), the words the cells print, and the text cells. texts/<language>.md
holds them: a `words` block, then one part for each text cell, named by the cell's id. A name in
braces is an address or a part this script writes; the nine QR Code AI addresses come from
examples/web-vite/texts/<language>.json, so each page leads to the site in its own language. {film} is
the film of the English notebook (distribution/readme-films.json) and {poster} its picture, with the
words of the publisher site for it (distribution/publisher/films). --check also reads README.md, which opens
each language on Google Colab and on Binder.

JUPYTER_EXECUTE is the `jupyter-execute` of an environment with nbclient, ipykernel and the hashed
requirements of binder/requirements.txt. Stdlib only.
"""
import argparse
import hashlib
import importlib.util
import json
import pathlib
import re
import subprocess
import sys
import tempfile
import unicodedata

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
_SPEC = importlib.util.spec_from_file_location("check_demo_notebook", ROOT / "scripts/check-demo-notebook.py")
demo = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(demo)

REPOSITORY = "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust"
RAW = "https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust"
COLAB = "https://colab.research.google.com/github/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/examples/notebooks/"
# Binder builds the tag its address names once: with main, each change would prepare the session again.
BINDER = "https://mybinder.org/v2/gh/qrcode-ai-com/qrcode-barcode-scanner-rust/{tag}?urlpath=doc/tree/examples/notebooks/"
GUIDE = "https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/"
DOCS = "https://qrcode-barcode-scanner.readthedocs.io/"
# The commit whose pictures the cells download. Each cell checks the bytes it gets.
SCENES_COMMIT = "f3a0f07d936e5b5b209255aa8fed4b1e7d95dc5f"
LANGUAGES = {"fr": "Français", "de": "Deutsch", "es": "Español", "pt-BR": "Português (Brasil)",
             "it": "Italiano", "ja": "日本語"}
PICTURES = ("parcel", "concert", "cafe", "museum", "market")
# The cells of the English notebook a language keeps, in order.
CELLS = ("intro", "install-title", "install", "sample-title", "sample", "report-title", "report", "pick-title",
         "pick", "own-title", "own", "scan-title", "scan", "outcomes-title", "outcomes", "formats", "more")
NINE = ("qr_scanner", "bc_scanner", "qr_python", "bc_python", "qr_create", "bc_create", "qr_app", "bc_app", "home")


def file_of(language):
    return f"scan-images.{language}.ipynb"


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def texts_of(language):
    """The words of the code cells and the text cells of a language, from texts/<language>.md."""
    source = (HERE / "texts" / f"{language}.md").read_text(encoding="utf-8")
    block, rest = re.fullmatch(r"<!-- words\n(.*?)\n-->\n(.*)", source, re.S).groups()
    words = dict(line.split(" = ", 1) for line in block.splitlines())
    parts = re.split(r"<!-- cell: ([a-z-]+) -->\n", rest)[1:]
    return words, dict(zip(parts[::2], (part.rstrip("\n") for part in parts[1::2])))


def addresses(language):
    links = json.loads((ROOT / f"examples/web-vite/texts/{language}.json").read_text(encoding="utf-8"))["links"]
    folder = language.lower()
    return {**links, "qr_python": links["qr_scanner"] + "/sdk/python", "bc_python": links["bc_scanner"] + "/sdk/python",
            "guide": GUIDE + folder, "docs": f"{DOCS}{folder}/latest/",
            "demo": f"https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/{folder}/",
            "readme": f"{REPOSITORY}/blob/main/docs/readme/README.{language}.md"}


def picture(path, alt, width=None):
    """A picture of this repository, its address changing with its bytes."""
    source = f"{RAW}/main/{path}?v={digest(ROOT / path)[:12]}"
    return f"![{alt}]({source})" if width is None else f'<img src="{source}" width="{width}" alt="{alt}">'


def film_of(language):
    """The address of the film on YouTube and its poster, which leads there. YouTube shows its subtitles."""
    films = json.loads((ROOT / "distribution/readme-films.json").read_text(encoding="utf-8"))
    name = next(name for name, film in films.items() if "examples/notebooks/scan-images.ipynb" in film["pages"])
    shown = json.loads((ROOT / f"distribution/publisher/films/{name}.json").read_text(encoding="utf-8"))[language]["picture"]
    address = films[name]["film"]
    return address, f'<a href="{address}">{picture(f"docs/assets/films/{name}.jpg", shown, 640)}</a>'


def scenes_of(language):
    folder = f"docs/assets/scenes/{language.lower()}"
    rows = json.loads((ROOT / folder / "scenes.json").read_text(encoding="utf-8"))["scenes"]
    return folder, {row["name"]: row for row in rows}


def parts_of(language, version):
    """What the names in braces of a language's text cells stand for."""
    folder, scenes = scenes_of(language)
    readme = (ROOT / f"docs/readme/README.{language}.md").read_text(encoding="utf-8")
    hero = re.search(r'scanner-hero-[\w-]+-light\.webp\?v=\w+" alt="([^"]+)"', readme)[1]
    families = json.loads((ROOT / f"examples/web-vite/texts/{language}.json").read_text(encoding="utf-8"))["families"]
    shown = [scenes[name] for name in PICTURES]
    cells = [picture(f"{folder}/{row['thumbnail']['file']}", row["alt"].replace("|", "&#124;"), 150) for row in shown]
    formats = [", ".join(dict.fromkeys(code["format"] for code in row["codes"])) for row in shown]
    others = {"en": "English", **LANGUAGES}
    film, poster = film_of(language)
    return {
        **addresses(language), "version": version, "pypi": f"https://pypi.org/project/{demo.PACKAGE}/{version}/",
        "banner": f"[{picture(f'docs/assets/readme/heroes/scanner-hero-{language}-light.webp', hero)}]"
                  f"({REPOSITORY}/blob/main/docs/readme/README.{language}.md)",
        "colab": f"[![Open In Colab](https://colab.research.google.com/assets/colab-badge.svg)]({COLAB}{file_of(language)})",
        "languages": language_line(language, others), "film": film, "poster": poster,
        "pictures": "\n".join("| " + " | ".join(row) + " |" for row in (
            [f"`{name}`" for name in PICTURES], ["---"] * len(PICTURES), cells, formats)),
        "formats": "\n".join(
            f"- **{families[key]['name']}** · {families[key]['formats']}" for key in ("qr", "matrix", "retail", "other")),
    }


def language_line(language, others=None, host=COLAB):
    """One link to the notebook in each other language."""
    others = others or {"en": "English", **LANGUAGES}
    return " · ".join(f"[{name}]({host}{'scan-images.ipynb' if code == 'en' else file_of(code)})"
                      for code, name in others.items() if code != language)


def width_of(text):
    return sum(2 if unicodedata.east_asian_width(mark) in "WF" else 1 for mark in text)


def code_changes(language, words):
    """What a language changes in the English code cells: (cell, English code, code of the language)."""
    folder, scenes = scenes_of(language)
    parcel = scenes["parcel"]
    if any((row["image"]["width"], row["image"]["height"]) != (1500, 1000) for row in scenes.values()):
        raise ValueError(f"{language}: the notebook draws on pictures of 1500 by 1000 pixels")
    if digest(ROOT / folder / parcel["image"]["file"]) != parcel["image"]["sha256"]:
        raise ValueError(f"{language}: scenes.json does not name the bytes of {parcel['image']['file']}")
    quoted = lambda text: json.dumps(text, ensure_ascii=False)
    longest = max(width_of(words[key]) for key in ("text", "payload", "place"))
    label = {key: quoted("  " + words[key] + " " * (longest - width_of(words[key]))) for key in ("text", "payload", "place")}
    expected = ", ".join(f"({quoted(code['symbology'])}, {quoted(code['text'])})" for code in parcel["codes"])
    names = ", ".join(name for name in PICTURES if name != "market")
    return [
        ("sample", r'"[0-9a-f]{40}/docs/assets/scenes/"', f'"{SCENES_COMMIT}/{folder}/"'),
        ("sample", r'SAMPLE_SHA256 = "[0-9a-f]{64}"', f'SAMPLE_SHA256 = "{parcel["image"]["sha256"]}"'),
        ("sample", r'label = \{"alt": "[^"]+"\}', f'label = {{"alt": {quoted(parcel["alt"])}}}'),
        ("report", r'"  text       "', label["text"]),
        ("report", r'"  payload    "', label["payload"]),
        ("report", r'"  measured as", geometry\["kind"\], "at", points', f'{label["place"]}, geometry["kind"], points'),
        ("report", r'print\("Scannability of the first code:", score\["value"\], "out of 100,", score\["grade"\]\)',
         f'print({quoted(words["score"])}, f\'{{score["value"]}}/100\', score["grade"])'),
        ("pick", r'# or parcel, .+', f'# {words["or"]} {names}'),
        ("pick", r'# Each sample picture is .+', f'# {words["size"]}'),
        ("own", r'# for example "label\.png"', f'# {words["example"]} "photo.png"'),
        ("own", r'"No code found\."', quoted(words["no code"])),
        ("own", r'"Set MY_IMAGE [^"]+"', quoted(words["set image"])),
        ("scan", r'EXPECTED = \{.+\}', f"EXPECTED = {{{expected}}}"),
        ("outcomes", r'label = \{"alt": "[^"]+"\}', f'label = {{"alt": {quoted(words["coffee"])}}}'),
        ("outcomes", r'"No code found, and the scan finished\."', quoted(words["finished"])),
        ("outcomes", r'"Not an image:"', quoted(words["not an image"])),
    ]


def build(language, english):
    """The notebook of a language without outputs."""
    words, texts = texts_of(language)
    cells = {cell["id"]: cell for cell in english["cells"]}
    version = demo.PIN.search(demo.text(cells["install"]))[1]
    parts = parts_of(language, version)
    code = {name: demo.text(cells[name]) for name in CELLS if cells[name]["cell_type"] == "code"}
    if set(texts) != set(CELLS) - set(code):
        raise ValueError(f"{language}: texts/{language}.md holds {sorted(texts)}")
    for name, pattern, new in code_changes(language, words):
        code[name], count = re.subn(pattern, lambda _: new, code[name])
        if count != 1:
            raise ValueError(f"{language}: {count} places of the English cell {name} match {pattern}")
    result = {**english, "cells": []}
    for name in CELLS:
        source = code[name] if name in code else re.sub(r"\{(\w+)\}", lambda found: parts[found[1]], texts[name])
        cell = {**cells[name], "source": source.splitlines(keepends=True)}
        if name in code:
            cell.update(execution_count=None, outputs=[])
        result["cells"].append(cell)
    return result


def stored(language, built):
    """The built notebook with the outputs the committed one stores, when its code is the same."""
    path = HERE / file_of(language)
    if not path.exists():
        return built
    old = json.loads(path.read_text(encoding="utf-8"))
    same = [demo.text(cell) for cell in demo.code_cells(old)] == [demo.text(cell) for cell in demo.code_cells(built)]
    return demo.save(old, built) if same else built


def problems_of(language, built):
    path = HERE / file_of(language)
    if not path.exists():
        return [f"{path.name} is missing: run examples/notebooks/languages.py --run JUPYTER_EXECUTE"]
    committed = json.loads(path.read_text(encoding="utf-8"))
    problems = [] if stored(language, built) == committed else [f"{path.name} is not what its texts give: run languages.py"]
    problems += demo.judge_saved(committed)
    shown = demo.MARKDOWN_LINK.findall("\n".join(demo.text(cell) for cell in committed["cells"] if cell["cell_type"] == "markdown"))
    known = addresses(language)
    problems += [f"links: no text cell has a link to {known[key]}" for key in NINE if known[key] not in shown]
    problems += [f"links: {address} is a page of another language" for address in shown
                 if address.startswith("https://qrcode-ai.com/") and address not in {known[key] for key in NINE}]
    return [f"{language}: {problem}" for problem in problems]


def problems_of_readme():
    """README.md opens the notebook of each language on Google Colab and on Binder, at the tag of its Binder button."""
    readme = (HERE / "README.md").read_text(encoding="utf-8")
    button = re.search(re.escape(BINDER + "scan-images.ipynb").replace(re.escape("{tag}"), r"(demos-v[\w.-]+)") + r"\)", readme)
    if not button:
        return ["README.md: no Binder button opens scan-images.ipynb at a demos-v tag"]
    hosts = {"Google Colab": COLAB, "Binder": BINDER.format(tag=button[1])}
    return [f"README.md: the line of the languages on {name} is not: {language_line('en', host=host)}"
            for name, host in hosts.items() if f"n {name}: {language_line('en', host=host)}." not in readme]


def run(jupyter, language, built):
    """Run a notebook from top to bottom in a new folder and return it with the outputs it gave."""
    with tempfile.TemporaryDirectory() as folder:
        source, done = pathlib.Path(folder, file_of(language)), pathlib.Path(folder, "executed.ipynb")
        source.write_text(json.dumps(built, ensure_ascii=False), encoding="utf-8")
        subprocess.run([jupyter, source.name, "--output", done.name], cwd=folder, check=True)
        executed = json.loads(done.read_text(encoding="utf-8"))
    problems = demo.judge_executed(executed)
    if problems:
        raise ValueError(f"{language}: {problems}")
    result = demo.save(executed, built)
    # What pip prints depends on the machine; a reader needs only its note on the kernel.
    install = next(cell for cell in result["cells"] if cell["id"] == "install")
    install["outputs"] = [{"name": "stdout", "output_type": "stream",
                           "text": ["Note: you may need to restart the kernel to use updated packages.\n"]}]
    return result


def main():
    parser = argparse.ArgumentParser(description="Build the notebook of each language.")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--check", action="store_true", help="compare with the committed notebooks")
    mode.add_argument("--run", metavar="JUPYTER_EXECUTE", help="run each notebook and store its outputs")
    args = parser.parse_args()
    english = json.loads((HERE / "scan-images.ipynb").read_text(encoding="utf-8"))
    problems = []
    if language_line("en") not in demo.text(english["cells"][0]):
        problems.append(f"en: the first cell of scan-images.ipynb lacks its line of languages: {language_line('en')}")
    problems += problems_of_readme()
    for language in LANGUAGES:
        built = build(language, english)
        if args.check:
            problems += problems_of(language, built)
            continue
        built = run(args.run, language, built) if args.run else stored(language, built)
        (HERE / file_of(language)).write_text(json.dumps(built, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
        print(f"wrote {file_of(language)}")
    for problem in problems:
        print(f"FAILED · {problem}", file=sys.stderr)
    if args.check and not problems:
        print(f"ok    the notebook in {len(LANGUAGES)} languages: its code, its words, its nine links, one stored run, and its Colab and Binder links in README.md")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
