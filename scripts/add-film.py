#!/usr/bin/env python3
"""Add a film to the publisher site and to the READMEs, from its texts and in one command.

  add-film.py NAME FOLDER    write the film NAME, or write it again, with its pictures (needs Pillow)
  add-film.py --self-test    a film of the site made again from its texts, and what is refused (stdlib only)

FOLDER holds the texts that the film has on YouTube, and one file for its pages:

  film.json        `times`: the start and the end of each line, in seconds
  texts/fr.json    one file for each language: its `title`, `intro`, `steps`, `result`, `privacy`, `note`,
                   and its `cues`, one for each of the `times`; a last line of `result` that gives an
                   address, `Guide: https://…`, is a link on the page, and site.json holds that address in
                   `links_read_outside_the_engine`, once opened, if no other file of the repository does
  thumbnail.jpg    its thumbnail, 1280x720
  page.json        `id` on YouTube, `published` (UTC), `seconds`, its length rounded;
                   `about`: the word that every description holds, such as WordPress;
                   `links`: the words of the first step that open a store, each with its `url`, and with
                   `urls` where a language has an address of its own; the first one is the button too;
                   `languages`: for each language the `slug` of its address, the `title` of its page (37 to
                   47 columns, in the words people search) and `picture`, what the thumbnail shows;
                   `readme`, if a README leads to the film: its `pages`, the `sentence` before the picture,
                   `sentences` for the pages that need their own, and `poster`, what the picture shows;
                   `play`, the middle of the play button in the thumbnail, when [640, 360] would hide its words

Nothing is written while a text is missing or does not fit: the program names every one of them. The
description of a page is made of the film's own sentences, from 140 to 160 columns. Where none fits, give a
`description` to that language in page.json. distribution/publisher/film-words.json holds the sentences
every film shares. Then commit, and stage the site: it is read from a commit.
"""
import argparse
import importlib.util
import io
import itertools
import json
import math
import pathlib
import re
import subprocess
import sys
import tempfile
import unicodedata

ROOT = pathlib.Path(__file__).resolve().parents[1]
SITE = ROOT / "distribution/publisher"
READMES = ROOT / "distribution/readme-films.json"
POSTERS = ROOT / "docs/assets/films"
TITLE, DESCRIPTION = range(37, 48), range(140, 161)  # the columns a search page shows: " · QR Code AI" follows a title
TEXTS = ("title", "intro", "steps", "result", "privacy", "note", "cues")
SUBTITLES = {"he": "iw", "nb": "no"}  # the languages that YouTube names otherwise
CURLY = {"af", "ca", "de", "en", "es", "fr", "is", "it", "nl", "pt-BR", "pt-PT", "ro", "tr", "uk", "vi"}
UNSPACED = {"ja", "zh-CN", "zh-TW"}
FULL_STOP = {"ja": "。", "zh-CN": "。", "zh-TW": "。", "hi": "।", "th": ""}
PRODUCT = "QR Code & Barcode Scanner"
ROW = ("pages", "sentence", "sentences", "poster")  # what readme-films.json says of a film, besides its address


def columns(text):
    """The room TEXT takes on a line: two for a Chinese, Japanese or Korean character, none for a mark over a letter."""
    return sum(0 if unicodedata.category(c) == "Mn" else 2 if unicodedata.east_asian_width(c) in "WF" else 1 for c in text)


def clean(lang, text):
    """The typography of the site: curly apostrophes and, in French, spaces that do not break."""
    text = " ".join(text.split(" ")).strip()
    if lang in CURLY:
        text = text.replace("'", "’")
    if lang == "fr":
        text = re.sub(r" ([:;?!»])", "\u00a0\\1", text).replace("« ", "«\u00a0")
    return text


def closed(lang, intro):
    """The first paragraph, which ends with the colon before the store's address on YouTube, as a whole text."""
    intro = re.sub(r"\s*ได้ที่:$", "", intro) if lang == "th" else intro
    return re.sub(r"[\s\u00a0]*[:：]$", FULL_STOP.get(lang, "."), intro)


def sentences(lang, text):
    """TEXT cut into its sentences. Thai has no full stop: there, the name of the product starts the next one.
    A Greek question ends with a semicolon."""
    if lang == "th":
        before, name, after = text.partition(PRODUCT)
        return [part for part in (before.strip(), name + after) if part]
    return [part.strip() for part in re.split(r"(?<=[.!?।؟;])\s+|(?<=[。？！])" if lang == "el" else r"(?<=[.!?।؟])\s+|(?<=[。？！])", text) if part.strip()]


def description(lang, text, about, captions, taken):
    """The first sentences of the film, or the one that names the product, then the sentences of its privacy
    text and the CAPTIONS that still fit. It holds the word ABOUT: a search page shows no other text."""
    glue, start = "" if lang in UNSPACED else " ", sentences(lang, closed(lang, text["intro"]))
    facts, options = [*sentences(lang, text["privacy"]), captions], []
    named = next((at for at, part in enumerate(start) if PRODUCT in part), 0)
    for first, last in {(first, last) for first in (0, named) for last in range(first + 1, len(start) + 1)}:
        for count in range(len(facts) + 1):
            for chosen in itertools.combinations(range(len(facts)), count):
                whole = glue.join([*start[first:last], *(facts[at] for at in chosen)])
                if columns(whole) in DESCRIPTION and about in whole and whole not in taken:
                    said = [at for at in chosen if at < len(facts) - 1]  # the first facts are the ones that matter
                    options.append((-first, last - first, -max(said, default=0), len(chosen) > len(said), columns(whole), whole))
    return max(options)[-1] if options else ""


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def write(path, value):
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


def collected(name, folder, site=SITE, readmes=READMES):
    """The block of the film NAME, its texts and its row for the READMEs, and every problem in FOLDER."""
    config, words, page = read(site / "site.json"), read(site / "film-words.json"), read(folder / "page.json")
    times, problems, taken = [math.floor(start) for start, _ in read(folder / "film.json")["times"]], [], set()
    for other in config["films"]:
        if other != name:
            taken |= {text["description"] for text in read(site / f"films/{other}.json").values()}
    if not re.fullmatch(r"[a-z0-9-]+", name) or not re.fullmatch(r"[\w-]{11}", page["id"]) \
            or not re.fullmatch(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ", page["published"]):
        problems.append("page.json: its name, its `id` on YouTube or the UTC time in `published` is not one")
    if times != sorted(set(times)) or times[-1] >= page["seconds"]:
        problems.append(f"film.json: the lines do not follow each other, second by second, inside {page['seconds']} seconds")
    found = {file.stem.replace("_", "-"): read(file) for file in sorted((folder / "texts").glob("*.json"))}
    entries, own = {}, {lang.replace("_", "-"): entry for lang, entry in page["languages"].items()}
    listing = [lang for lang in config["languages"] if "list" in words.get(lang, {})]
    for lang in sorted(set(found) ^ set(own)):
        problems.append(f"{lang}: no text in {'page.json' if lang in found else 'texts/'}")
    for lang in sorted(set(listing) ^ set(found)):
        problems.append(f"{lang}: no text of this film" if lang in listing else f"{lang}: film-words.json has no sentences")
    for lang in [lang for lang in listing if lang in found and lang in own]:
        missing = [key for key in TEXTS if not found[lang].get(key)] + [key for key in ("slug", "title", "picture") if not own[lang].get(key)]
        if missing:
            problems.append(f"{lang}: no {', '.join(missing)}")
            continue
        text = {key: [clean(lang, line) for line in found[lang][key]] if isinstance(found[lang][key], list) else clean(lang, found[lang][key])
                for key in TEXTS}
        given = clean(lang, own[lang].get("description", ""))
        entry = {"slug": own[lang]["slug"], "title": clean(lang, own[lang]["title"]),
                 "description": given or description(lang, text, page["about"], words[lang]["captions"], taken),
                 "picture": clean(lang, own[lang]["picture"]), "heading": text["title"], "intro": closed(lang, text["intro"]),
                 **{key: text[key] for key in ("steps", "result", "privacy", "note")}, "lines": text["cues"]}
        taken.add(entry["description"])
        for key, room in (("title", TITLE), ("description", DESCRIPTION)):
            if columns(entry[key]) not in room:
                problems.append(f"{lang}: a {key} of {columns(entry[key])} columns, not {room[0]} to {room[-1]}: {entry[key]}")
        if len(entry["lines"]) != len(times):
            problems.append(f"{lang}: {len(entry['lines'])} cues for {len(times)} times")
        for word in page["links"]:
            if word not in entry["steps"][0]:
                problems.append(f"{lang}: the first step does not name {word}")
        for mark in re.findall(r"\{\w+\}", json.dumps(entry, ensure_ascii=False)):
            problems.append(f"{lang}: the mark {mark} is still in the text")
        entries[lang] = entry
    block = {"id": page["id"], "lang": "en", "published": page["published"], "seconds": page["seconds"],
             "subtitles": {lang: code for lang, code in SUBTITLES.items() if lang in entries}, "links": page["links"],
             "times": times, "not_translated": [lang for lang in config["languages"] if lang not in entries]}
    row = {"film": f"https://www.youtube.com/watch?v={page['id']}", **{key: page["readme"][key] for key in ROW if key != "sentences" or key in page["readme"]}} \
        if "readme" in page else None
    held = {path: other for other, film in read(readmes).items() if other != name for path in film["pages"]}
    for path in row["pages"] if row else ():
        if path in held or not (ROOT / path).is_file():
            problems.append(f"{path}: " + (f"it leads to the film {held[path]}" if path in held else "no such README"))
    return block, entries, row, problems


def poster(picture, play):
    """PICTURE with a play button around the point PLAY, for a README: no page of a package shows a player."""
    from PIL import Image, ImageDraw, ImageFilter
    finer, (across, down) = 4, play

    def mask(kind, *points):
        drawn = Image.new("L", (1280 * finer, 720 * finer), 0)
        getattr(ImageDraw.Draw(drawn), kind)([(x * finer, y * finer) for x, y in points], fill=255)
        return drawn.resize(picture.size, Image.LANCZOS)

    def disc(radius, lower=0):
        return mask("ellipse", (across - radius, down - radius + lower), (across + radius, down + radius + lower))

    white, dark = Image.new("RGB", picture.size, "white"), Image.new("RGB", picture.size, (22, 17, 53))
    shadow = disc(66, 4).filter(ImageFilter.GaussianBlur(8)).point(lambda value: value * 2 // 5)
    made = Image.composite(dark, picture, shadow)
    made = Image.composite(white, made, disc(66))
    made = Image.composite(Image.blend(picture, dark, 0.93), made, disc(61))
    return Image.composite(white, made, mask("polygon", (across - 16, down - 27), (across + 31, down), (across - 16, down + 27)))


def jpeg(picture, heaviest):
    """The bytes of PICTURE as a JPEG of at most HEAVIEST bytes."""
    for quality in range(88, 38, -4):
        out = io.BytesIO()
        picture.save(out, "JPEG", quality=quality, optimize=True, progressive=True)
        if out.tell() <= heaviest:
            return out.getvalue()
    raise SystemExit(f"a picture stays above {heaviest} bytes")


def add(name, folder):
    """Write the film NAME of FOLDER, then run the two programs that finish its pictures and its READMEs."""
    from PIL import Image
    block, entries, row, problems = collected(name, folder)
    play = read(folder / "page.json").get("readme", {}).get("play", [640, 360])
    thumbnail = Image.open(folder / "thumbnail.jpg").convert("RGB")
    if thumbnail.size != (1280, 720):
        problems.append(f"thumbnail.jpg is {thumbnail.width}x{thumbnail.height}, not 1280x720")
    if problems:
        raise SystemExit("\n".join([*problems, f"{len(problems)} to repair, nothing is written"]))
    pictures = load("build-publisher-pictures.py")
    config = read(SITE / "site.json")
    # The oldest film first: a page shows the last one of site.json first.
    config["films"] = dict(sorted({**config["films"], name: block}.items(), key=lambda film: film[1]["published"]))
    config["pictures"].setdefault(f"assets/film-{name}-small.webp", {"from": f"distribution/publisher/assets/film-{name}.jpg", "size": [720, 405]})
    (SITE / "site.json").write_text(pictures.record_text(config), encoding="utf-8")
    write(SITE / f"films/{name}.json", entries)
    (SITE / f"assets/film-{name}.jpg").write_bytes(jpeg(thumbnail.resize((1200, 675), Image.LANCZOS), pictures.HEAVIEST_PICTURE))
    if row:
        films = read(READMES)
        front = {key: value for key, value in films.get(name, {}).items() if key == "front_page"}  # not a text of page.json
        write(READMES, {**films, name: {**row, **front}})
        (POSTERS / f"{name}.jpg").write_bytes(jpeg(poster(thumbnail, play), 250_000))
    for program in ("build-publisher-pictures.py", *(["build-readme-actions.py"] if row else [])):
        subprocess.run([sys.executable, str(ROOT / "scripts" / program)], cwd=ROOT, check=True)
    print(f"{name}: {len(entries)} pages of the site, " + (f"the README of {', '.join(row['pages'])}" if row else "no README"))
    return 0


def load(program):
    spec = importlib.util.spec_from_file_location(program.removesuffix(".py").replace("-", "_"), ROOT / "scripts" / program)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def self_test():
    """A film of the site, written as its texts on YouTube, gives the same pages; each defect is named."""
    config, films, failures = read(SITE / "site.json"), read(READMES), []
    name = next(name for name in config["films"] if name in films)
    block, pages = config["films"][name], read(SITE / f"films/{name}.json")

    def attempt(change=lambda folder, page: None):
        with tempfile.TemporaryDirectory() as made:
            folder = pathlib.Path(made)
            (folder / "texts").mkdir()
            write(folder / "film.json", {"times": [[second + 0.3, second + 1] for second in block["times"]]})
            for lang, text in pages.items():
                colon = "：" if lang in UNSPACED else ":"
                write(folder / f"texts/{lang.replace('-', '_')}.json", {
                    **{key: text[key] for key in ("steps", "result", "privacy", "note")}, "title": text["heading"], "cues": text["lines"],
                    "intro": re.sub(r"[.。।]$", "", text["intro"]) + colon})
            page = {"id": block["id"], "published": block["published"], "seconds": block["seconds"], "about": "x", "links": block["links"],
                    "readme": {key: films[name][key] for key in ROW if key in films[name]},
                    "languages": {lang: {key: text[key] for key in ("slug", "title", "picture", "description")} for lang, text in pages.items()}}
            change(folder, page)
            write(folder / "page.json", page)
            return collected(name, folder)

    def text_of(lang, **changes):
        return lambda folder, page: write(folder / f"texts/{lang}.json", {**read(folder / f"texts/{lang}.json"), **changes})

    again, entries, row, problems = attempt()
    if problems or again != block or row != films[name]:
        failures.append(f"the film {name} is not made again from its texts: {problems or 'another block'}")
    for lang, entry in entries.items():
        if lang != "th" and entry != pages[lang]:  # the last words of a Thai paragraph are not the ones of the others
            failures.append(f"the film {name} has other words in {lang}: {[key for key in entry if entry[key] != pages[lang][key]]}")
    longer = [*pages["fr"]["steps"], "Une étape de plus."]
    _, entries, _, problems = attempt(text_of("fr", steps=longer))
    if problems or entries["fr"]["steps"] != longer:
        failures.append(f"a film with one more step loses it: {problems}")
    text = {"intro": "Read the codes of a picture, in a sentence of a good length. " + PRODUCT + " is a free test:",
            "privacy": "The picture stays on your computer. No account."}
    made = description("en", text, "test", "With subtitles.", set())
    if made != f"Read the codes of a picture, in a sentence of a good length. {PRODUCT} is a free test. The picture stays on your computer. With subtitles.":
        failures.append(f"another description: {made!r}")
    if description("en", text, "another word", "With subtitles.", set()):
        failures.append("a description does not hold the word of the film")
    if description("en", text, "test", "With subtitles.", {made}) == made:
        failures.append("two pages share a description")
    refusals = {
        "a language without its texts": (lambda folder, page: (folder / "texts/fr.json").unlink(), "fr: no text in texts/"),
        "a language without its page": (lambda folder, page: page["languages"].pop("fr"), "fr: no text in page.json"),
        "a text without a part": (text_of("fr", note=""), "fr: no note"),
        "a line without its text": (text_of("fr", cues=pages["fr"]["lines"][1:]), "fr: " + str(len(block["times"]) - 1) + " cues"),
        "a mark that nobody replaced": (text_of("fr", result="{menu}"), "fr: the mark {menu}"),
        "a store that the first step does not name": (text_of("fr", steps=["x", "y", "z"]), "fr: the first step does not name"),
        "a long title": (lambda folder, page: page["languages"]["fr"].update(title="x" * 48), "fr: a title of 48 columns"),
        "a short description": (lambda folder, page: page["languages"]["fr"].update(description="x"), "fr: a description of 1 columns"),
        "texts that no description can hold": (lambda folder, page: (page["languages"]["fr"].pop("description"), text_of("fr", intro="x", privacy="x")(folder, page)), "fr: a description of 0 columns"),
        "a line after the end": (lambda folder, page: page.update(seconds=1), "film.json: the lines do not follow"),
        "a time that is not UTC": (lambda folder, page: page.update(published="2026-12-27"), "page.json: "),
        "a README of another film": (lambda folder, page: page["readme"].update(pages=[next(path for other, film in films.items() if other != name for path in film["pages"])]), "it leads to the film"),
    }
    for case, (change, needle) in refusals.items():
        found = attempt(change)[3]
        if not any(needle in problem for problem in found):
            failures.append(f"{case} is accepted: {found}")
    print("\n".join(failures) or f"self-test ok: {name} made again, {len(refusals)} defects named")
    return 1 if failures else 0


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("name", nargs="?", help="the word of its files, such as vscode")
    parser.add_argument("folder", nargs="?", type=pathlib.Path)
    parser.add_argument("--self-test", action="store_true")
    options = parser.parse_args()
    if options.self_test:
        return self_test()
    if not options.folder:
        parser.error("a NAME and a FOLDER, or --self-test")
    return add(options.name, options.folder)


if __name__ == "__main__":
    sys.exit(main())
