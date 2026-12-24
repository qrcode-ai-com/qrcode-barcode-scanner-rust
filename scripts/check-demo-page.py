#!/usr/bin/env python3
"""Check what a demo page says about itself, from the page.json the page driver wrote.

  check-demo-page.py PAGE_JSON [--example DIR] [--version X.Y.Z] [--wasm-sha256 HEX]
      [--page-key KEY] [--in-frame] [--ten-links]
  check-demo-page.py --languages LANGUAGES_JSON --example DIR
  check-demo-page.py --self-test

distribution/acceptance/drivers/web-page.mjs opens a page, scans through it and writes page.json:
the package the page names, the engine it loaded and every link it shows. The scans themselves are
judged by scripts/destination-acceptance.py. This script judges the rest:

  links     the page shows the six QR Code AI links, each with its exact address: the two scanner
            pages, the two guides of this example (its page KEY on the site, such as
            sdk/javascript) and the two generator pages. The Joomla module instead shows one optional publisher link
            to comply with Joomla Extensions Directory checklist C2.3.6: the home page in the
            language of the site (scripts/site-pages.json). --ten-links also asks for
            the two app pages, the QR code for a link and the Code 128 barcode.
  package   the page names the browser package, at the expected version
  engine    the loaded engine reports that same version
  module    the page names the SHA-256 of the WebAssembly module of that package

--example DIR reads the expected version and the page key from the example's package.json (its
dependency and its homepage, which is the guide of the QR journey) and the expected SHA-256 from
the module installed in its node_modules. --version, --wasm-sha256 and --page-key give them
directly, for a page whose source is not on this machine. --in-frame also requires that the page was found in a
frame of the address that was opened, as a preview is on a hosted editor.

--languages judges a page that exists in several languages, from the languages.json that
examples/web-vite/test/languages.mjs wrote: one row per page, next to the texts of the example
(texts/TAG.json) and the codes that docs/assets/scenes states for its pictures: those of a folder such
as fr, whose words are in French, and the English ones for the others and for a language without a
folder. Each page must be there, stay where it was opened, and be in its language: the direction it is
read in, its head, what it says after a scan, when there is no
code, when a file is refused and when a text is copied. It reads the exact codes of each of its
pictures and announces them, fetches no picture of another language, and a picture in its language
opens QR Code AI in that language. It names its own canonical address and the same alternates as every
other page, both ways, with English as x-default. Its links to qrcode-ai.com are those of its language
and of no other. Its two lists of languages hold the names that README.md shows and folds, in that
order, with its own in sight, and the keyboard alone reaches each one. Nothing is cut at three widths.

Stdlib only. Exit 0 when the page passes, 1 when it does not, 2 for usage or a missing input.
"""
import argparse
import hashlib
import html
import json
import pathlib
import re
import sys

PACKAGE = "@qrcode-ai-com/qrcode-barcode-scanner-wasm"
SITE = "https://qrcode-ai.com/en-US"
SITE_PAGES = pathlib.Path(__file__).resolve().with_name("site-pages.json")
GUIDE = f"{SITE}/qr-code-scanner/"
DEMO = "https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/"
ROOT = pathlib.Path(__file__).resolve().parent.parent
SCENES = ROOT / "docs/assets/scenes"
# What a page in any language writes as the English one does: names, and the three words that the
# scanner's own interface takes.
SAME_IN_EVERY_LANGUAGE = {
    "QR Code & Barcode Scanner", "QR Code AI", "Node.js", "Python", "Rust", "Go", "PHP", "JavaScript",
    "ChatGPT", "Claude", "Gemini", "Grok", "Perplexity", "Copilot", "DeepSeek", "Meta AI", "Qwen",
    "frame", "fast", "full",
}
RIGHT_TO_LEFT = {"ar", "fa", "he", "ur"}
ENGLISH = re.compile(r"\b(the|and|of|to|is|are|your|you|with|from|for|this|it|in|on|or|not|a|an)\b")


def links_of(page_key):
    """Required publisher links when credits are visible."""
    if page_key == "integrations/joomla":
        return ()  # judged below: one home page, in the language of the site
    return (
        f"{SITE}/qr-code-scanner",
        f"{SITE}/barcode-scanner",
        f"{SITE}/qr-code-scanner/{page_key}",
        f"{SITE}/barcode-scanner/{page_key}",
        f"{SITE}/qr-code-generator",
        f"{SITE}/barcode-generator",
    )


MORE_LINKS = (
    f"{SITE}/qr-code-scanner/app",
    f"{SITE}/barcode-scanner/app",
    f"{SITE}/qr-code-generator/link",
    f"{SITE}/barcode-generator/code-128",
)


def judge(page, version, wasm_sha256, page_key, in_frame=False, ten_links=False):
    """The problems of one page.json, as text; none when the page passes."""
    problems = []
    shown = [link.get("href") for link in page.get("links", []) if isinstance(link, dict)]
    for address in links_of(page_key) + (MORE_LINKS if ten_links else ()):
        if address not in shown:
            problems.append(f"links: no link to {address}")
    if page_key == "integrations/joomla":
        languages = json.loads(SITE_PAGES.read_text(encoding="utf-8"))["languages"]
        homes = {pages["home"] for pages in languages.values()}
        publisher = [href for href in shown if isinstance(href, str) and href.startswith("https://qrcode-ai.com")]
        if not homes.intersection(publisher):
            problems.append("links: no link to the home page of QR Code AI in one of its languages")
        if len(publisher) > 1:
            problems.append("links: Joomla permits only one publisher link")
    package = page.get("package") if isinstance(page.get("package"), dict) else {}
    if package.get("name") != PACKAGE:
        problems.append(f"package: the page names {package.get('name')!r}, not {PACKAGE!r}")
    if package.get("version") != version:
        problems.append(f"package: the page names version {package.get('version')!r}, expected {version!r}")
    if package.get("engine_version") != version:
        problems.append(f"engine: the loaded engine reports {package.get('engine_version')!r}, expected {version!r}")
    if package.get("wasm_sha256") != wasm_sha256:
        problems.append(f"module: the page names SHA-256 {package.get('wasm_sha256')!r}, expected {wasm_sha256!r}")
    if in_frame and page.get("in_frame") is not True:
        problems.append("frame: the page was not found in a frame of the address that was opened")
    return problems


def parts_of(value):
    """Every piece of text of a language file, cut where the page puts a link or code."""
    if isinstance(value, dict):
        return set().union(*map(parts_of, value.values()), set())
    if isinstance(value, list):
        return set().union(*map(parts_of, value), set())
    pieces = re.split(r"\[|\]\([^)]*\)|`", str(value))
    return {" ".join(piece.split()) for piece in pieces} - {""}


def plural(tag, count):
    """The plural form of a count from 0 to 99 in a language of the page, as Intl.PluralRules names it."""
    language = tag.split("-")[0]
    unit, teen = count % 10, 10 < count < 20
    if language in ("id", "ja", "ko", "ms", "th", "vi", "zh"):
        return "other"
    if language == "ar":
        return ("zero", "one", "two")[count] if count < 3 else "few" if count < 11 else "many"
    if language in ("he", "sl") and count == 2:
        return "two"
    if language == "is":
        return "one" if unit == 1 and not teen else "other"
    if language == "lt":
        return "other" if unit == 0 or teen else "one" if unit == 1 else "few"
    if language in ("pl", "ru", "sr", "uk"):
        if unit == 1 and (count == 1 or language != "pl" and not teen):
            return "one"
        return "few" if unit in (2, 3, 4) and not teen else "other" if language == "sr" else "many"
    if language == "ro" and (count == 0 or 1 < count < 20) or language in ("cs", "sk") and count in (2, 3, 4) or language == "sl" and count in (3, 4):
        return "few"
    return "one" if count == 1 or count == 0 and language in ("fr", "hi", "pt") else "other"


def menu_order(readme):
    """The names of the languages as the first lines of README.md list them: those in sight, then the folded ones."""
    rows = re.findall(r'<p align="center">(.*?)</p>', readme, re.S)[:2]
    # A name keeps its words, or its signs, together with entities that a page of the demo does not write.
    return [[" ".join(html.unescape(re.sub(r"<[^>]+>|&NoBreak;", "", name)).split()) for name in row.split("·")] for row in rows]


def judge_languages(rows, texts, held, translated, order):
    """The problems of the pages in several languages, as text; none when they all pass.

    rows        the pages of languages.json
    texts       the language files of the example, by tag
    held        by tag, what each picture of its page holds, as symbology:text, in the order of the page
    translated  by tag, the pictures whose words are in that language
    order       the names of the languages that a menu shows, and those that it folds
    """
    problems = []
    pages = {row.get("tag"): row for row in rows}
    address = {tag: DEMO + (f"{one['language']['folder']}/" if one["language"]["folder"] else "")
               for tag, one in texts.items()}
    for tag in sorted(set(texts) ^ set(pages)):
        problems.append(f"{tag}: {'the page was not opened' if tag in texts else 'no text file is for this page'}")
    english = set(pages.get("en", {}).get("lines", []))
    for tag, row in pages.items():
        if tag not in texts:
            continue
        said, script = texts[tag], texts[tag]["script"]
        codes = sorted(held[tag]["parcel"])

        def expect(ok, what):
            if not ok:
                problems.append(f"{tag}: {what}")

        expect(row["status"] == 200 and row["landed"] == row["opened"],
               f"opened {row['opened']}, answered {row['status']} at {row['landed']}")
        # The head, and the structured data.
        expect(row["lang"] == tag, f"the page says its language is {row['lang']!r}")
        direction = "rtl" if tag.split("-")[0] in RIGHT_TO_LEFT else "ltr"
        expect(row["direction"] == direction, f"the page is read {row['direction']}, not {direction}")
        expect(row["in_html"], "its title and its heading are not in the HTML before a script runs")
        for name, shown, text in (("title", row["title"], said["meta"]["title"]), ("heading", row["h1"], [said["intro"]["title"]]),
                                  ("description", row["description"], said["meta"]["description"]),
                                  ("shared title", row["social"]["title"], said["intro"]["title"]),
                                  ("shared description", row["social"]["description"], said["meta"]["share"]),
                                  ("shared picture's text", row["social"]["alt"], said["meta"]["image"]),
                                  ("shared language", row["social"]["locale"], said["language"]["og"])):
            expect(shown == text, f"the {name} is {shown!r}, not the text of its language")
        graph = [one for data in row["data"] for one in data.get("@graph", [data])]
        expect(graph and all(one.get("inLanguage") == tag for one in graph), "its structured data names another language")
        questions = [one["name"] for part in graph for one in part.get("mainEntity", [])]
        expect(questions == [one["question"] for one in said["questions"]["list"]], "its structured questions are not those of its language")
        # The addresses, both ways.
        expect(row["canonical"] == [address[tag]] and row["social"]["url"] == address[tag],
               f"the canonical address is {row['canonical']}, not {address[tag]}")
        alternates = dict(map(tuple, row["alternates"]))
        expect(len(alternates) == len(row["alternates"]), "an alternate is named twice")
        expect(alternates.pop("x-default", None) == address.get("en"), "x-default is not the English page")
        for other in sorted(set(texts) | set(alternates)):
            back = dict(map(tuple, pages.get(other, {}).get("alternates", [])))
            expect(other in texts and alternates.get(other) == address.get(other),
                   f"its alternate for {other} is {alternates.get(other)}")
            expect(back.get(tag) == address[tag], f"hreflang goes one way: the page in {other} does not name this one")
        # The links to QR Code AI.
        ours = [link["href"] for link in row["links"] if re.match(r"https://(www\.)?qrcode-ai\.com(/|$)", link["href"])]
        home = f"https://qrcode-ai.com/{said['language']['site']}"
        for href in sorted(set(ours)):
            expect(href == home or href.startswith(f"{home}/"), f"a link leads to another language of QR Code AI: {href}")
        for key, href in said["links"].items():
            expect(href in ours, f"no link to {key}, {href}")
        # The words: a text of the English page is there only when the language writes it the same.
        if tag != "en":
            own = parts_of(said) | SAME_IN_EVERY_LANGUAGE | {one["language"]["name"] for one in texts.values()}
            for line in row["lines"]:
                sentence = len(line.split()) > 3 and ENGLISH.search(line)
                if line in english and (line not in own or sentence):
                    expect(False, f"not translated: {line!r}")
        # What it says while it runs.
        found = script["found"][plural(tag, len(codes))].replace("{count}", str(len(codes)))
        expect(row["scan"]["state"] == "result" and row["scan"]["codes"] == codes, f"the parcel gave {row['scan']['codes']}, not {codes}")
        expect(row["scan"]["summary"].startswith(found), f"after a scan it says {row['scan']['summary']!r}, not {found!r}")
        # Its pictures: the codes of each one, as scanned and as announced, and no other language's.
        for name in sorted(set(held[tag]) ^ set(row["pictures"])):
            expect(False, f"the picture {name} is on the page or in its source, not in both")
        for name in sorted(set(held[tag]) & set(row["pictures"])):
            picture = row["pictures"][name]
            expect(picture["codes"] == sorted(held[tag][name]), f"the picture {name} gave {picture['codes']}, not {sorted(held[tag][name])}")
            expect(picture["announced"] == [code.split(":", 1)[1] for code in held[tag][name]], f"it announces {picture['announced']} for the picture {name}")
            expect(picture["alt"] == said["pictures"][name]["alt"], f"the picture {name} is described as {picture['alt']!r}")
            for code in picture["announced"] if name in translated.get(tag, ()) else ():
                if code.startswith("https://qrcode-ai.com"):
                    expect(f"{code}/".startswith(f"{said['links']['home']}/"), f"the picture {name} opens {code}, not a page in this language")
        folders = {one["language"]["folder"]: other for other, one in texts.items() if one["language"]["folder"]}
        for picture in row["fetched"]:
            *path, name = picture.split("/")
            language = next((folders[part] for part in path if part in folders), "en")
            expect(language == (tag if re.split(r"[-.]", name)[0] in translated.get(tag, ()) else "en"), f"it fetched {picture}, a picture of the page in {language}")
        expect(not row["undrawn"], f"pictures did not load: {row['undrawn']}")
        expect(row["none"]["state"] == "empty" and row["none"]["summary"].startswith(script["none"]),
               f"without a code it says {row['none']['summary']!r}, not {script['none']!r}")
        refusal = script["refused"] + " " + script["refusals"]["QRS-001"].replace("{name}", "notes.png").replace("{code}", "QRS-001")
        expect(row["refused"]["state"] == "error" and row["refused"]["summary"] == refusal,
               f"it refuses a file with {row['refused']['summary']!r}, not {refusal!r}")
        copied = script["saidCopied"]["code"].replace("{number}", "1")
        expect(row["copied"] == copied, f"after a copy it says {row['copied']!r}, not {copied!r}")
        # The menu of languages, and the room for the words.
        # The language of the page is always in sight, first when the others fold it. The Tab key goes
        # through the names in sight, then the fold, which Enter opens, then the names it held.
        named = {one["language"]["name"]: other for other, one in texts.items()}
        shown, folded = ([named[name] for name in names if name in named] for names in order)
        if tag in folded:
            shown, folded = [tag, *shown], [other for other in folded if other != tag]
        listed = [(link["text"], link["lang"], link["current"] == "page", link["folded"]) for link in row["menu"]["links"]]
        expect(listed == [(texts[other]["language"]["name"], other, other == tag, other in folded) for other in [*shown, *folded]],
               f"the menu of languages holds {listed}")
        expect(row["menu"]["reached"] == [*shown, "summary", *folded], f"the Tab key goes through {row['menu']['reached']} in the menu of languages")
        expect(row["foot"] == [*shown, *folded], f"the foot of the page lists {row['foot']}")
        for width, cut in row["misfits"].items():
            for what in cut:
                expect(False, f"{width} px wide: {what}")
    return problems


def language_inputs(example):
    """By tag: the texts of an example, what each picture holds, and which ones are in the language."""
    texts = {}
    for path in sorted((pathlib.Path(example) / "texts").glob("*.json")):
        texts[path.stem] = json.loads(path.read_text(encoding="utf-8"))
    if "en" not in texts or len(texts) < 2:
        raise ValueError(f"{example}/texts holds no page in another language than English")

    def codes_in(folder):
        if folder and not (SCENES / folder).is_dir():
            return {}
        scenes = json.loads((SCENES / folder / "scenes.json").read_text(encoding="utf-8"))["scenes"]
        return {one["name"]: [f"{code['symbology']}:{code['text']}" for code in one["codes"]] for one in scenes}

    # The last picture of the gallery holds no code, and is not one of the scenes.
    english = {**codes_in(""), "coffee": []}
    own = {tag: codes_in(one["language"]["folder"]) for tag, one in texts.items() if tag != "en"}
    return texts, {tag: {**english, **own.get(tag, {})} for tag in texts}, own


def expected(args):
    """(version, wasm sha256, page key) from the options; raises ValueError with what is missing."""
    version, digest, page_key = args.version, args.wasm_sha256, args.page_key
    if args.example:
        example = pathlib.Path(args.example)
        manifest = json.loads((example / "package.json").read_text(encoding="utf-8"))
        version = version or manifest.get("dependencies", {}).get(PACKAGE)
        module = example / "node_modules" / PACKAGE / "qrcode-barcode-scanner_bg.wasm"
        digest = digest or hashlib.sha256(module.read_bytes()).hexdigest()
        homepage = str(manifest.get("homepage", ""))
        if not page_key and homepage.startswith(GUIDE) and len(homepage) > len(GUIDE):
            page_key = homepage[len(GUIDE):]
    if not version or not digest or not page_key:
        raise ValueError("give --example DIR, or --version, --wasm-sha256 and --page-key")
    return version, digest, page_key


def self_test_languages():
    """The pages in five languages that pass, then each fault that must be refused."""
    def text_file(tag, folder, name, site, word):
        return {"language": {"tag": tag, "folder": folder, "name": name, "site": site, "og": tag, "label": word},
                "links": {"home": f"https://qrcode-ai.com/{site}", "qr_scanner": f"https://qrcode-ai.com/{site}/{word}"},
                "meta": {"title": f"{word} title", "description": f"{word} description", "share": f"{word} share", "image": f"{word} image"},
                "pictures": {name: {"alt": f"{word} {name}"} for name in ("parcel", "drink", "coffee")},
                "intro": {"title": f"{word} heading"}, "questions": {"list": [{"question": f"{word} question", "answer": f"{word} answer"}]},
                "script": {"found": {"one": f"{{count}} {word}", "other": f"{{count}} {word}s"}, "none": f"{word} none", "refused": f"{word} refused",
                           "refusals": {"QRS-001": f"{word} {{name}} ({{code}})"}, "saidCopied": {"code": f"{word} copied {{number}}"}}}

    texts = {"en": text_file("en", "", "English", "en-US", "scan"), "fr": text_file("fr", "fr", "Français", "fr-FR", "lecture"),
             "pt-BR": text_file("pt-BR", "pt-br", "Português", "pt-BR", "leitura"),
             "pl": text_file("pl", "pl", "Polski", "pl-PL", "skan"), "ar": text_file("ar", "ar", "العربية", "ar-AE", "مسح")}
    # Two codes have a form of their own in Polish and in Arabic, which says it without the number.
    texts["pl"]["script"]["found"].update(few="{count} skany", many="{count} skanów")
    texts["ar"]["script"]["found"].update(two="مسحان")
    after = {"en": "2 scans", "fr": "2 lectures", "pt-BR": "2 leituras", "pl": "2 skany", "ar": "مسحان"}
    codes = ["code128:A", "qr_code:B"]
    held = {tag: {"parcel": codes[::-1], "drink": ["ean13:C"], "coffee": []} for tag in texts}
    held["fr"]["parcel"] = ["qr_code:https://qrcode-ai.com/fr-FR", "code128:A"]
    own = {"fr": {"parcel"}, "pt-BR": {}, "pl": {}, "ar": {}}
    order = menu_order('<p align="center">\n  <b>English</b>&nbsp;· <a href="fr">Fran&NoBreak;çais</a>&nbsp;· <a href="es">Español</a>&nbsp;· <a href="pt">Português</a>\n</p>'
                       '<p align="center"><a href="pl">Polski</a>&nbsp;· <a href="ar">العربية</a></p>')
    menus = {tag: (["en", "fr", "pt-BR"], ["pl", "ar"]) for tag in ("en", "fr", "pt-BR")}
    menus |= {"pl": (["pl", "en", "fr", "pt-BR"], ["ar"]), "ar": (["ar", "en", "fr", "pt-BR"], ["pl"])}
    address = {tag: DEMO + (f"{one['language']['folder']}/" if one["language"]["folder"] else "") for tag, one in texts.items()}

    def rows():
        made = []
        for tag, one in texts.items():
            word = one["language"]["label"]
            photos = f"scenes/{'fr' if tag == 'fr' else '2026-12-22'}/parcel"
            made.append({
                "pictures": {name: {"codes": sorted(inside), "announced": [code[code.index(":") + 1:] for code in inside], "alt": f"{word} {name}"}
                             for name, inside in held[tag].items()},
                "fetched": [f"{photos}.jpg", f"{photos}-thumb.webp", "scenes/2026-12-22/drink.jpg", "logo.png"], "undrawn": [],
                "tag": tag, "opened": address[tag], "landed": address[tag], "status": 200, "lang": tag, "in_html": True, "direction": "rtl" if tag == "ar" else "ltr",
                "title": f"{word} title", "h1": [f"{word} heading"], "description": f"{word} description",
                "social": {"title": f"{word} heading", "description": f"{word} share", "locale": tag, "url": address[tag], "alt": f"{word} image"},
                "data": [{"@graph": [{"inLanguage": tag, "mainEntity": [{"name": f"{word} question"}]}]}],
                "canonical": [address[tag]], "alternates": [*map(list, address.items()), ["x-default", DEMO]],
                "links": [{"href": href} for href in one["links"].values()], "lines": [f"{word} title", "Python", "English"],
                "scan": {"state": "result", "summary": after[tag], "codes": sorted(held[tag]["parcel"])}, "none": {"state": "empty", "summary": f"{word} none"},
                "refused": {"state": "error", "summary": f"{word} refused {word} notes.png (QRS-001)"}, "copied": f"{word} copied 1",
                "menu": {"reached": [*menus[tag][0], "summary", *menus[tag][1]],
                         "links": [{"text": texts[name]["language"]["name"], "lang": name, "current": "page" if name == tag else None, "folded": name in menus[tag][1]}
                                   for name in sum(menus[tag], [])]},
                "foot": sum(menus[tag], []),
                "misfits": {"390": []}})
        return made

    cases = (
        ("good", lambda made: None, None),
        ("missing-translation", lambda made: made.pop(1), "fr: the page was not opened"),
        ("english-title", lambda made: made[1].update(title="scan title"), "fr: the title is 'scan title'"),
        ("english-line", lambda made: made[1]["lines"].append("scan title"), "fr: not translated: 'scan title'"),
        ("english-words", lambda made: [one["lines"].append("Scan the code of the box") for one in made], "fr: not translated: 'Scan the code"),
        ("english-lang", lambda made: made[2].update(lang="en"), "pt-BR: the page says its language is 'en'"),
        ("mirrored", lambda made: made[1].update(direction="rtl"), "fr: the page is read rtl, not ltr"),
        ("not-mirrored", lambda made: made[4].update(direction="ltr"), "ar: the page is read ltr, not rtl"),
        ("one-way-hreflang", lambda made: made[2]["alternates"].pop(1), "fr: hreflang goes one way: the page in pt-BR"),
        ("other-alternate", lambda made: made[0]["alternates"][1].__setitem__(1, address["pt-BR"]), "en: its alternate for fr is"),
        ("no-default", lambda made: made[1]["alternates"].pop(), "fr: x-default is not the English page"),
        ("english-canonical", lambda made: made[1].update(canonical=[DEMO]), "fr: the canonical address is"),
        ("link-to-english", lambda made: made[1]["links"].append({"href": f"{SITE}/qr-code-scanner"}), "fr: a link leads to another language of QR Code AI"),
        ("link-without-language", lambda made: made[1]["links"].append({"href": "https://qrcode-ai.com/"}), "fr: a link leads to another language of QR Code AI"),
        ("missing-link", lambda made: made[2]["links"].pop(), "pt-BR: no link to qr_scanner"),
        ("sent-away", lambda made: made[0].update(landed=address["fr"]), "en: opened"),
        ("wrong-code", lambda made: made[1]["scan"].update(codes=["qr_code:B"]), "fr: the parcel gave"),
        ("english-photo", lambda made: made[1]["pictures"]["parcel"].update(codes=codes), "fr: the picture parcel gave"),
        ("wrong-text", lambda made: made[1]["pictures"]["parcel"].update(announced=["B", "A"]), "fr: it announces ['B', 'A'] for the picture parcel"),
        ("english-destination", lambda made: made[1]["pictures"]["parcel"].update(announced=[f"{SITE}/qr-code-scanner", "A"]), "fr: the picture parcel opens"),
        ("lost-photo", lambda made: made[0]["pictures"].pop("drink"), "en: the picture drink is on the page or in its source"),
        ("english-alt", lambda made: made[1]["pictures"]["parcel"].update(alt="scan parcel"), "fr: the picture parcel is described as 'scan parcel'"),
        ("other-photo", lambda made: made[0]["fetched"].append("scenes/fr/parcel.jpg"), "en: it fetched"),
        ("both-photos", lambda made: made[1]["fetched"].append("found/parcel-qr-code.webp"), "fr: it fetched"),
        ("no-photo", lambda made: made[2]["undrawn"].append(f"{DEMO}found/drink-ean13.webp"), "pt-BR: pictures did not load"),
        ("english-result", lambda made: made[1]["scan"].update(summary="2 scans"), "fr: after a scan it says"),
        ("other-plural", lambda made: made[3]["scan"].update(summary="2 skans"), "pl: after a scan it says '2 skans', not '2 skany'"),
        ("english-none", lambda made: made[1]["none"].update(summary="scan none"), "fr: without a code it says"),
        ("english-refusal", lambda made: made[1]["refused"].update(summary="scan refused"), "fr: it refuses a file with"),
        ("english-copy", lambda made: made[1].update(copied="scan copied 1"), "fr: after a copy it says"),
        ("menu", lambda made: made[1]["menu"]["links"].pop(), "fr: the menu of languages holds"),
        ("unmarked", lambda made: made[1]["menu"]["links"][1].update(current=None), "fr: the menu of languages holds"),
        ("hidden-language", lambda made: made[3]["menu"]["links"][0].update(folded=True), "pl: the menu of languages holds"),
        ("other-order", lambda made: made[0]["menu"]["links"].reverse(), "en: the menu of languages holds"),
        ("fold-out-of-reach", lambda made: made[0]["menu"].update(reached=["en", "fr", "pt-BR"]), "en: the Tab key goes through"),
        ("short-foot", lambda made: made[4]["foot"].pop(), "ar: the foot of the page lists"),
        ("cut", lambda made: made[2]["misfits"]["390"].append("p is too narrow"), "pt-BR: 390 px wide: p is too narrow"),
    )
    failures = []
    for name, change, needle in cases:
        made = json.loads(json.dumps(rows()))
        change(made)
        problems = judge_languages(made, texts, held, own, order)
        if (needle is None) != (not problems) or (needle and not any(needle in row for row in problems)):
            failures.append(f"languages {name}: {problems}")
    return failures, len(cases)


def self_test():
    good = {
        "in_frame": True,
        "package": {"name": PACKAGE, "version": "9.9.9", "engine_version": "9.9.9", "wasm_sha256": "ab" * 32},
        "links": [{"text": "x", "href": address, "rel": None} for address in links_of("sdk/test")],
    }
    failures = []

    def expect(name, change, needle, in_frame=False):
        page = json.loads(json.dumps(good))
        change(page)
        problems = judge(page, "9.9.9", "ab" * 32, "sdk/test", in_frame)
        if (needle is None) != (not problems) or (needle and not any(needle in row for row in problems)):
            failures.append(f"{name}: {problems}")

    expect("good", lambda page: None, None)
    expect("good-in-frame", lambda page: None, None, in_frame=True)
    expect("missing-scanner-page", lambda page: page["links"].pop(1),
           "no link to https://qrcode-ai.com/en-US/barcode-scanner")
    expect("missing-guide", lambda page: page["links"].pop(2),
           "no link to https://qrcode-ai.com/en-US/qr-code-scanner/sdk/test")
    expect("guide-of-another-example", lambda page: page["links"][3].update(href=f"{SITE}/barcode-scanner/sdk/other"),
           "no link to https://qrcode-ai.com/en-US/barcode-scanner/sdk/test")
    expect("missing-generator", lambda page: page["links"].pop(5),
           "no link to https://qrcode-ai.com/en-US/barcode-generator")
    expect("homepage-only", lambda page: page.update(links=[{"href": "https://qrcode-ai.com/"}]),
           "no link to https://qrcode-ai.com/en-US/qr-code-scanner")
    for ten, extra, valid in ((True, MORE_LINKS, True), (True, MORE_LINKS[1:], False), (False, (), True)):
        page = dict(good, links=good["links"] + [{"href": address} for address in extra])
        if valid == bool(judge(page, "9.9.9", "ab" * 32, "sdk/test", ten_links=ten)):
            failures.append(f"ten-links {ten} {len(extra)}")
    expect("other-package", lambda page: page["package"].update(name="other"), "package: the page names 'other'")
    expect("other-version", lambda page: page["package"].update(version="9.9.8"), "names version '9.9.8'")
    expect("other-engine", lambda page: page["package"].update(engine_version="9.9.8"), "engine reports '9.9.8'")
    expect("engine-not-loaded", lambda page: page["package"].update(engine_version="not loaded yet"),
           "engine reports 'not loaded yet'")
    expect("other-module", lambda page: page["package"].update(wasm_sha256="cd" * 32), "module: the page names")
    expect("no-package", lambda page: page.pop("package"), "package: the page names None")
    expect("not-in-frame", lambda page: page.update(in_frame=False), "frame: the page was not found", in_frame=True)
    joomla = dict(good, links=[{"href": "https://qrcode-ai.com/fr-FR"}, {"href": "https://qrc-ai.com/76xMa"}])
    for label, links, valid in (("one", joomla["links"], True), ("missing", [], False),
                                ("no-language", [{"href": "https://qrcode-ai.com/"}], False),
                                ("extra", joomla["links"] + good["links"], False)):
        issues = judge(dict(joomla, links=links), "9.9.9", "ab" * 32, "integrations/joomla")
        if valid == bool(issues):
            failures.append(f"Joomla {label}: {issues}")
    more, count = self_test_languages()
    failures += more
    for failure in failures:
        print(f"SELF-TEST FAILED · {failure}", file=sys.stderr)
    print(f"self-test: {'FAILED' if failures else 'ok'} (21 pages, {count} sets of languages)")
    return 1 if failures else 0


def main(argv=None):
    parser = argparse.ArgumentParser(description="Check what a demo page says about itself.")
    parser.add_argument("page", nargs="?", help="the page.json written by web-page.mjs")
    parser.add_argument("--example", help="the example's folder, with its package.json and node_modules")
    parser.add_argument("--version", help="the expected package and engine version, X.Y.Z")
    parser.add_argument("--wasm-sha256", help="the expected SHA-256 of the WebAssembly module")
    parser.add_argument("--page-key", help="the example's guide on the site, such as sdk/javascript")
    parser.add_argument("--in-frame", action="store_true", help="the page must sit in a frame of the opened address")
    parser.add_argument("--ten-links", action="store_true",
                        help="also require the two app pages, the QR code for a link and the Code 128 barcode")
    parser.add_argument("--languages", action="store_true",
                        help="the file is the languages.json of a page in several languages")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    if not args.page or (args.languages and not args.example):
        parser.print_usage(sys.stderr)
        return 2
    if args.languages:
        try:
            rows = json.loads(pathlib.Path(args.page).read_text(encoding="utf-8"))["pages"]
            texts, held, own = language_inputs(args.example)
        except (OSError, ValueError, KeyError, StopIteration) as error:
            print(f"check-demo-page: {error}", file=sys.stderr)
            return 2
        problems = judge_languages(rows, texts, held, own, menu_order((ROOT / "README.md").read_text(encoding="utf-8")))
        for problem in problems:
            print(f"FAILED · {problem}", file=sys.stderr)
        print(f"{'FAILED' if problems else 'ok'}    {len(rows)} pages: {', '.join(row['tag'] for row in rows)}")
        return 1 if problems else 0
    try:
        page = json.loads(pathlib.Path(args.page).read_text(encoding="utf-8"))
        version, digest, page_key = expected(args)
    except (OSError, ValueError) as error:
        print(f"check-demo-page: {error}", file=sys.stderr)
        return 2
    if not isinstance(page, dict):
        print("check-demo-page: the file does not hold one JSON object", file=sys.stderr)
        return 2
    problems = judge(page, version, digest, page_key, args.in_frame, args.ten_links)
    for problem in problems:
        print(f"FAILED · {problem}", file=sys.stderr)
    print(f"{'FAILED' if problems else 'ok'}    {page.get('frame')} · {PACKAGE} {version}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
