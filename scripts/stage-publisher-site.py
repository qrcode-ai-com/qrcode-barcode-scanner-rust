#!/usr/bin/env python3
"""Stage the publisher site, qrcode-ai-com/qrcode-ai-com.github.io, from one commit of this repository.

  stage-publisher-site.py stage [--revision REV] --archive SKILL.tar.gz --module PACKAGE.zip --out DIR
  stage-publisher-site.py verify DIR
  stage-publisher-site.py readback DIR ORIGIN [--receipt FILE]
  stage-publisher-site.py --self-test --archive SKILL.tar.gz --module PACKAGE.zip

The site's repository is never edited by hand: `stage` writes all of it from distribution/publisher
at REV, read from git and never from the working tree:

  - each page of site.json, its body fragment from pages/ in the one layout below, as
    `<path>/index.html`, with site.css as `assets/site.css` and the pictures of assets/;
  - the pages of our films, which have no fragment. A film is one block of `films` in site.json and
    one file, films/<name>.json, with its texts in each language: the stage writes one page for each
    of those languages, one page that lists the films of a language, and the sections {{films}} and
    {{films.line}} of the home and install pages. film-words.json holds the sentences they share, and
    scripts/add-film.py adds a film;
  - the languages of site.json, English first: a page that carries a `group` exists once in each of
    them, names each translation with `hreflang`, English as `x-default`, and every page shows the
    one menu of languages. `not_translated`, in site.json or in the block of a film, lists the languages
    that still wait for a page of a group, and those pages name only the translations that exist. The
    home, install and help pages wait for none. The privacy and licences pages have no group: they are
    in English only;
  - the pictures of a language, where site.json holds them under `languages.<code>.pictures`: a page
    writes `<img {{market}}>` and the stage fills its file, its true size and its description. The
    text of a code comes from the scenes.json beside the photograph ({{market.data_matrix}}), and so
    does the address of the original ({{market.original}}). Another photograph is another entry there;
  - the page where a visitor tries our Joomla module, /joomla-demo/, and the same page with the module
    in each other language it has. The module on it is the published one: PACKAGE.zip is the file that
    integrations/joomla/updates.xml names, with its sha256. scripts/joomla_demo.py writes from it the
    two tags and the block that a Joomla page holds, and the module's own files go to the addresses
    where Joomla serves them. joomla-demo.js is ours: its button hands the sample picture to the module.
    The package stands beside the page, so that `verify` can read it. When a new module is published,
    the same command with the new file makes the pages again;
  - the page GitHub Pages shows for an unknown address (404.html, not indexed), the icons,
    robots.txt, and sitemap.xml with the site's pages, their translations and the demo,
    and the pages of site.json's `beside`, which other repositories serve under this origin.
    sitemap.txt holds the same addresses alone;
  - the file that proves the site to Google Search Console, named by `search_console` in site.json,
    with the one line Google asks for. It is not a page: no page rule reads it, and the sitemap
    leaves it out;
  - the public key of IndexNow, `index_now` in site.json, which scripts/index-now.py names when it
    tells search engines which pages changed. It is not a page either;
  - REPOSITORY.md as README.md, mirror/ as .github/workflows/, the engine's LICENSE, `.nojekyll`;
  - the agent skill at `.well-known/agent-skills/` (Agent Skills discovery 0.2.0: index.json and
    the archive) and at `.well-known/skills/` (the older index, file by file). The archive is the
    published release file passed with --archive, never rebuilt: its sha256 must be the one
    site.json pins, and its files must equal the skill's source at the release commit;
  - SOURCE.json: the schema, this repository and REV, the skill archive, the Joomla package, and the
    sha256 of every staged file.

Before writing, the stage checks every page: nothing that runs, no form, remote image or inline
style, no frame but the one player of a film page. The footer of each page promises that it runs no
scripts, apart from a film page and the pages of the Joomla module, whose footers say what they run. On
the module's pages the stage takes out, once each, the parts that it wrote itself (the content security
policy, the tags, the block of the module and the button), and the rest follows the same rules. Then
come the one stylesheet, the declared guide poster, canonical URL,
translations, language, viewport and color-scheme declarations, a title of 50 to 60 columns and a description of 140 to
160, where a Chinese, Japanese or Korean character takes two and a sign above or below a letter
none, no two alike. In another language than English, no
sentence is left in English, apart from the short names of buttons marked `lang="en"`, and each link
to qrcode-ai.com opens the pages of that language. The one <script> a page holds is a block of JSON-LD data, which no browser runs:
it is written from site.json and compared with it. Each picture is a file of assets/ that a page
shows with its true size and a text alternative. site.json names the picture of this repository it
comes from: the same bytes, or a smaller copy that scripts/build-publisher-pictures.py makes again
when that source changes. Each internal link and anchor resolves in the staged tree, every page is linked
from another one, no page holds more than twelve links to qrcode-ai.com, and each external link is a
file of this repository at REV or appears in a file of this repository outside
distribution/publisher and this program (or in site.json, as the skill's release or in its short list
of links read outside this repository).
The stylesheet loads nothing.

`verify` stages the commit SOURCE.json names again, with the two archives of the tree under test, and
compares: same files, same bytes, nothing else beside `.git`. `readback` reads each page, the
stylesheet and the skill files from the published ORIGIN and compares bytes and content types.
Exit 0 when the step passes, 1 when it fails, 2 for usage. Stdlib only.
"""
import argparse
import datetime
import functools
import hashlib
import html
import html.parser
import io
import json
import pathlib
import re
import subprocess
import sys
import tarfile
import tempfile
import unicodedata
import urllib.error
import urllib.parse
import urllib.request

import joomla_demo
from satellite_stage import REPOSITORY, ROOT, Refused, git, tree

NAME = "stage-publisher-site"
SOURCE = "distribution/publisher"
PROGRAM = "scripts/stage-publisher-site.py"
SCHEMA = "qrscan-publisher-site/1"
SOURCE_SCHEMA = "qrscan-publisher-site-source/1"
DISCOVERY_SCHEMA = "https://schemas.agentskills.io/discovery/0.2.0/schema.json"
ORIGIN = "https://qrcode-ai-com.github.io"
URL = re.compile(r"https?://[^\s<>\"'`()\[\]{}|\\^]+")
FORBIDDEN_TAGS = {"script", "noscript", "iframe", "frame", "frameset", "object", "embed", "applet", "form",
                  "input", "button", "picture", "source", "video", "audio", "canvas", "svg", "math",
                  "style", "base", "template"}
SERVED_TYPES = {".html": ("text/html",), ".css": ("text/css",), ".json": ("application/json",),
                ".md": ("text/markdown", "text/plain"), ".mjs": ("text/javascript", "application/javascript"),
                ".js": ("text/javascript", "application/javascript"), ".wasm": ("application/wasm",),
                ".zip": ("application/zip", "application/x-zip-compressed"),
                ".gz": ("application/gzip", "application/x-gzip"), ".jpg": ("image/jpeg",),
                ".png": ("image/png",), ".webp": ("image/webp",), ".xml": ("application/xml", "text/xml"),
                ".ico": ("image/vnd.microsoft.icon", "image/x-icon"), ".txt": ("text/plain",)}
NOT_SERVED = ("README.md", "LICENSE", "SOURCE.json", ".nojekyll")
DATA = "application/ld+json"
PRODUCT_SITE = "https://qrcode-ai.com"
SCENES = "docs/assets/scenes"  # the sample photographs, with the text of their codes in scenes.json
RAW = REPOSITORY.replace("https://github.com/", "https://raw.githubusercontent.com/")
# The front page of the repository that a regional language reads.
FRONT_PAGES = {"es-MX": "es", "fr-CA": "fr", "zh-HK": "zh-TW"}
# The links whose address and words site.json holds once per language: they change when a page of
# ours outside this site is translated.
NAMED_LINKS = ("demo", "python_docs")
# A language of the site always has these pages. Another group may wait for a translation.
IN_EVERY_LANGUAGE = ("home", "install", "support")
GUIDE_POSTER = "/assets/canva-guide.jpg"  # shared; a language with a photograph of its own has canva-guide-<code>.jpg
MOST_PRODUCT_LINKS = 12
# A film page shows one player and no other frame. The address is YouTube's privacy-enhanced one:
# https://support.google.com/youtube/answer/171780
PLAYER = "https://www.youtube-nocookie.com/embed/"
FILM_ID = re.compile(r"[A-Za-z0-9_-]{11}")
FILMS, FILM_WORDS = "films", "film-words.json"  # the texts of each film, and the sentences of all their pages
FILM_TEXTS = {"slug", "title", "description", "picture", "heading", "intro", "steps", "result", "privacy", "note", "lines"}
FILM_ADDRESS = re.compile(r"(.+?)\s*[:：]\s*(https://\S+)")  # a line of a film's text that gives an address
# The words of a name, of a command or of a line of code, one after the other, without what stands before them.
LEFT_TO_RIGHT = re.compile(r"[.]?[^\W_][!-~]*(?: [!-~]+)*|[@#$/[<{-][!-~]*[A-Za-z][!-~]*(?: [!-~]+)*", re.ASCII)
# The pages of the Joomla module. Their policy refuses any other script, and any request from the page to
# another site. A policy in a page does not reach the worker of the module, which has the one of its own
# response, and GitHub Pages sends none: that worker asks for the engine beside it and for nothing else.
MODULE_SCRIPT = "joomla-demo.js"
MODULE_BUTTON = '<button type="button" class="action" id="scan-sample">Scan this picture</button>'
MODULE_POLICY = ("default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; worker-src 'self'; connect-src 'self'; "
                 "img-src 'self' blob:; style-src 'self'; base-uri 'none'; form-action 'none'")
FILM_CARDS = 3  # the films a page shows beside its own subject; the list of a language shows them all
TITLE_LENGTH, DESCRIPTION_LENGTH = range(50, 61), range(140, 161)
ENGLISH = "en"
# Words of English prose that no other language of the site uses. Two of them in one sentence are a
# sentence that was not translated.
ENGLISH_WORDS = {"the", "and", "with", "your", "from", "this", "that", "are", "is", "of", "for", "you", "it", "its",
                 "which", "how", "can", "each", "when", "what", "to", "be", "if", "into", "every", "has", "not"}
# The words above that another language writes the same way: they prove nothing in its texts.
SHARED_WITH_ENGLISH = {"af": {"is", "of"}, "ca": {"has"}, "cs": {"to"}, "da": {"for", "to"}, "hu": {"be", "is"}, "lt": {"to"},
                       "nb": {"for", "to"}, "nl": {"is", "of"}, "pl": {"to"}, "ro": {"are"}, "sk": {"to"}, "sl": {"to"},
                       "sr": {"to"}, "vi": {"to"}}
LONGEST_ENGLISH_NAME = 8  # words in one element marked lang="en" on a page of another language
VOID_TAGS = {"area", "br", "col", "hr", "img", "link", "meta", "wbr"}
INLINE_TAGS = {"a", "abbr", "b", "bdi", "br", "cite", "em", "i", "img", "kbd", "small", "span", "strong", "sub", "sup", "wbr"}
ICON, TOUCH_ICON, CARD = "/assets/icon-96.png", "/assets/apple-touch-icon.png", "/assets/card.jpg"
CARD_SIZE = (1200, 630)
HEAVIEST_PICTURE = 100_000
HEAVIEST_CARD = 130_000  # the social preview: apps fetch it, a reader of the site never does
PROOF = re.compile(r"google[0-9a-f]{16}\.html")
INDEX_NOW = re.compile(r"[0-9a-f]{32}")


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def commit_of(revision, root):
    try:
        return git("rev-parse", "--verify", f"{revision}^{{commit}}", root=root).decode().strip()
    except subprocess.CalledProcessError as error:
        raise Refused(f"{revision} is not a commit of this repository") from error


@functools.lru_cache(maxsize=None)
def committed(commit, path, root):
    """The bytes of PATH at COMMIT. They never change, and the self-test stages one commit many times."""
    return git("show", f"{commit}:{path}", root=root)


@functools.lru_cache(maxsize=None)
def committed_tree(commit, prefix, root):
    """The files under PREFIX at COMMIT, read once for the same reason: copy the answer before a change."""
    return tree(commit, prefix, root)


def source_of(commit, root):
    """The files of distribution/publisher at COMMIT and its site.json."""
    files = dict(committed_tree(commit, SOURCE, root))
    try:
        config = json.loads(files["site.json"])
    except (KeyError, ValueError) as error:
        raise Refused(f"{SOURCE}/site.json is missing or is not JSON at {commit}") from error
    if config.get("schema") != SOURCE_SCHEMA:
        raise Refused(f"{SOURCE}/site.json is not a {SOURCE_SCHEMA} record")
    add_films(config, files)
    check_routes(config)
    named = {"site.json", "site.css", "REPOSITORY.md", "assets/favicon.ico", MODULE_SCRIPT, config["not_found"]["source"]}
    named.update([FILM_WORDS] if config.get("films") else [])
    named.update(page["source"] for page in config["pages"])
    named.update(page["poster"][1:] for page in config["pages"] if "poster" in page)
    named.update(path for path, picture in config["pictures"].items() if "size" in picture)
    named.update(language["card"][1:] for language in config["languages"].values())
    for path in files:
        if path not in named and not path.startswith("mirror/"):
            raise Refused(f"{SOURCE}/{path} is neither a page of site.json nor a file the stage uses")
    for path in sorted(named - set(files)):
        raise Refused(f"{SOURCE}/{path} is missing at {commit}")
    files.update(originals(config["pictures"], commit, root))
    for path in sorted(named | set(config["pictures"])):
        if path.endswith((".jpg", ".png", ".webp")):
            picture_size(path, files[path])
            heaviest = HEAVIEST_CARD if f"/{path}" == CARD else HEAVIEST_PICTURE
            if len(files[path]) > heaviest:
                raise Refused(f"{path} weighs {len(files[path])} bytes, more than {heaviest}")
    if not files["assets/favicon.ico"].startswith(b"\0\0\1\0"):
        raise Refused("assets/favicon.ico is not an icon file")
    config["shown"] = pictures_of_languages(config, files, commit, root)
    config["thumbnails"] = {}
    for name in config.get("films", {}):
        if thumbnail(name)[1:] not in config["pictures"]:
            raise Refused(f"the film {name} has no small picture {thumbnail(name)} in `pictures`")
        config["thumbnails"][thumbnail(name)] = picture_size(thumbnail(name), files[thumbnail(name)[1:]])
    return files, config


def module_page(config):
    """The page of the Joomla module: the one page of site.json with a `module`, its last sentence and its languages."""
    pages = [page for page in config["pages"] if "module" in page]
    if len(pages) != 1:
        raise Refused(f"site.json has {len(pages)} pages for the Joomla module instead of one")
    return pages[0]


def module_release(commit, root):
    """The version, the address and the sha256 of the Joomla package published at COMMIT."""
    return joomla_demo.published(committed(commit, joomla_demo.UPDATES, root).decode())


def module_file(config, release):
    """Where the tree holds the package: beside the page of the module, under the name of its release."""
    return module_page(config)["path"].removesuffix("index.html") + release["url"].rsplit("/", 1)[1]


def module_of(config, package, release):
    """The published module in PACKAGE, once each of its languages has a name in site.json."""
    module = joomla_demo.Module(package, release)
    names, own = sorted(module_page(config)["module"]["languages"]), module.distinct_languages()
    if names != own:
        raise Refused(f"site.json names the languages {', '.join(names)} of the Joomla module, which has {', '.join(own)}")
    return module


def module_pages(config):
    """The pages of the module, by its language: the one of site.json in English, and the same page with the
    module in each other language. Those are not indexed: their readers are the same, only the module changes."""
    page, pages = module_page(config), {}
    for tag, name in page["module"]["languages"].items():
        if tag == joomla_demo.ENGLISH:
            pages[tag] = dict(page, tag=tag)
            continue
        pages[tag] = dict(page, tag=tag, path=page["path"].replace("index.html", f"{tag.lower()}/index.html"),
                          title=f"{page['title']}, in {name}", description=f"{name}: {page['description']}")
        del pages[tag]["url"]
    return pages


def pages_of(config):
    """Every page the stage writes but the one for an unknown address: those of site.json, and the module's."""
    return [*(page for page in config["pages"] if "module" not in page), *module_pages(config).values()]


def module_parts(config, page):
    """What only a page of the module holds, as the stage writes it. The rest of the page follows the rules of the site."""
    module = config["joomla"]
    return {"policy": f'<meta http-equiv="Content-Security-Policy" content="{MODULE_POLICY}">',
            "tags": "\n".join([*module.tags(), f'<script src="/assets/{MODULE_SCRIPT}" type="module"></script>']),
            "block": module.markup(page["tag"]).rstrip("\n"), "button": MODULE_BUTTON}


def module_marks(config, page, body):
    """BODY with what it says of the module: its version, its files, its languages, and the module itself."""
    module, parts, links = config["joomla"], module_parts(config, page), []
    for tag, other in module_pages(config).items():
        current = ' aria-current="page"' if tag == page["tag"] else ""
        links.append(f'<li><a href="/{other["path"].removesuffix("index.html")}" lang="{tag}"{current}>'
                     f'{html.escape(page["module"]["languages"][tag])}</a></li>')
    direction = config["languages"].get(page["tag"].split("-")[0], {}).get("dir")
    for name, value in {"version": module.version, "size": f"{len(module.package) / 1e6:.1f} MB",
                        "download": html.escape(module.release["url"]), "release": html.escape(module.release["page"]),
                        "languages": "\n".join(links), "lang": f'lang="{page["tag"]}"' + (f' dir="{direction}"' if direction else ""),
                        "button": parts["button"], "block": parts["block"]}.items():
        body = body.replace(f"{{{{module.{name}}}}}", value)
    return body


def ordinary(config, page, text):
    """TEXT of a page without the parts of the Joomla module, which a page of the module holds once each."""
    for name, part in module_parts(config, page).items() if "tag" in page else ():
        if text.count(part) != 1:
            raise Refused(f"{page['path']} does not hold the {name} of the Joomla module as the stage writes it")
        text = text.replace(part, "")
    return text


def record_in(files, path):
    try:
        return json.loads(files[path])
    except (KeyError, ValueError) as error:
        raise Refused(f"{SOURCE}/{path} is missing or is not JSON") from error


def add_films(config, files):
    """Add to CONFIG the pages of its films: one for each language of films/<name>.json, and one that
    lists the films of each language of film-words.json. A language without a text must be waiting."""
    films = config.get("films", {})
    if not films:
        return
    words = config["film_words"] = record_in(files, FILM_WORDS)
    waiting = config.setdefault("not_translated", {})
    listing = [lang for lang, own in words.items() if "list" in own]
    for lang in set(words) - set(config["languages"]):
        raise Refused(f"{FILM_WORDS} has words in {lang}, which is no language of the site")
    pages = []
    for name, film in films.items():
        texts = film["texts"] = record_in(files, f"{FILMS}/{name}.json")
        times, links = film["times"], film["links"]
        if times != sorted(set(times)) or times[0] < 0 or times[-1] >= film["seconds"]:
            raise Refused(f"the times of the film {name} do not follow each other inside its {film['seconds']} seconds")
        for lang, text in texts.items():
            if lang not in listing:
                raise Refused(f"the film {name} has a text in {lang}, for which {FILM_WORDS} has no words")
            if set(text) != FILM_TEXTS:
                raise Refused(f"the text of the film {name} in {lang} has other parts: {', '.join(sorted(set(text) ^ FILM_TEXTS))}")
            if len(text["lines"]) != len(times):
                raise Refused(f"the film {name} has {len(text['lines'])} lines in {lang} for {len(times)} times")
            for word in links:
                if word not in text["steps"][0]:
                    raise Refused(f"the first step of the film {name} in {lang} does not name {word}")
            path = f"{films_folder(config, lang)}{text['slug']}/index.html"
            pages.append({"source": f"{FILMS}/{name}.json", "path": path, "url": served(path), "group": f"film-{name}",
                          "lang": lang, "film": name, "title": text["title"], "description": text["description"],
                          "poster": f"/assets/film-{name}.jpg", "poster_alt": text["picture"]})
        waiting[f"film-{name}"] = film.get("not_translated", [])
    for lang in listing:
        path = f"{films_folder(config, lang)}index.html"
        pages.append({"source": FILM_WORDS, "path": path, "url": served(path), "group": "films", "lang": lang,
                      "title": words[lang]["list"]["title"], "description": words[lang]["list"]["description"]})
    config["pages"] = [*config["pages"], *pages]


def films_folder(config, lang):
    """The folder of the films in LANG: /videos/ in English, and the word of the language after its code."""
    return f"{'' if lang == ENGLISH else lang.lower() + '/'}{config['film_words'][lang]['list']['slug']}/"


def pictures_of_languages(config, files, commit, root):
    """What the pages say of the pictures of `languages.<code>.pictures`, by file: the true size, the
    original in this repository and, for a sample scene, the format and the text of each code."""
    shown, scenes = {}, {}
    for lang, language in config["languages"].items():
        texts = [files[page["source"]].decode() for page in config["pages"] if language_of(page) == lang]
        for name, entry in language.get("pictures", {}).items():
            if not any(f"{{{{{name}}}}}" in text for text in texts):
                raise Refused(f"site.json holds a picture {name} in {lang}, which no page in {lang} shows")
            path = entry["src"].lstrip("/")
            if path not in config["pictures"]:
                raise Refused(f"the picture {name} in {lang}, {entry['src']}, is not one of `pictures`")
            origin = config["pictures"][path]["from"]
            folder, _, file = origin.rpartition("/")
            if folder == SCENES or folder.startswith(f"{SCENES}/"):
                if folder not in scenes:
                    scenes[folder] = json.loads(committed(commit, f"{folder}/scenes.json", root))["scenes"]
                codes = next((scene["codes"] for scene in scenes[folder]
                              if file in (scene["image"]["file"], scene["thumbnail"]["file"])), [])
            else:
                codes = []
            shown[entry["src"]] = {"size": picture_size(path, files[path]), "from": origin, "codes": codes}
    return shown


def originals(pictures, commit, root):
    """The PICTURES served as they are in this repository, once the reduced ones prove up to date."""
    files = {}
    for path, picture in sorted(pictures.items()):
        try:
            original = committed(commit, picture["from"], root)
        except subprocess.CalledProcessError as error:
            raise Refused(f"{path} comes from {picture['from']}, which is not in this repository at {commit}") from error
        if "size" not in picture:
            files[path] = original
        elif picture.get("made") != made_from(original, picture):
            raise Refused(f"{path} is older than {picture['from']}: run scripts/build-publisher-pictures.py")
    return files


def made_from(original, picture):
    """The digest build-publisher-pictures.py records: the source's bytes, the region and the size."""
    return sha256(original + json.dumps([picture.get("region"), picture["size"]]).encode())


def picture_size(path, data):
    """The (width, height) of a JPEG, PNG or WebP picture, read from its own header."""
    kind = pathlib.PurePosixPath(path).suffix
    if kind == ".png" and data.startswith(b"\x89PNG\r\n\x1a\n") and data[12:16] == b"IHDR":
        return int.from_bytes(data[16:20], "big"), int.from_bytes(data[20:24], "big")
    if kind == ".webp" and data[:4] == b"RIFF" and data[8:15] == b"WEBPVP8":
        if data[15:16] == b" ":
            return tuple(int.from_bytes(data[at:at + 2], "little") & 0x3FFF for at in (26, 28))
        if data[15:16] == b"L":
            bits = int.from_bytes(data[21:25], "little")
            return (bits & 0x3FFF) + 1, (bits >> 14 & 0x3FFF) + 1
        if data[15:16] == b"X":
            return tuple(int.from_bytes(data[at:at + 3], "little") + 1 for at in (24, 27))
    if kind == ".jpg" and data.startswith(b"\xff\xd8\xff") and data.endswith(b"\xff\xd9"):
        at = 2
        while at + 9 < len(data) and data[at] == 0xFF:
            marker, length = data[at + 1], int.from_bytes(data[at + 2:at + 4], "big")
            if 0xC0 <= marker <= 0xCF and marker not in (0xC4, 0xC8, 0xCC):
                return int.from_bytes(data[at + 7:at + 9], "big"), int.from_bytes(data[at + 5:at + 7], "big")
            at += 2 + length
    raise Refused(f"{path} is not a readable {kind[1:].upper()} picture")


def language_of(page):
    return page.get("lang", ENGLISH)


def translations(config, page):
    """The address of PAGE in each language, by hreflang, and of the English one for all the others."""
    if "group" not in page:
        return {}
    group = {language_of(other): other["url"] for other in config["pages"] if other.get("group") == page["group"]}
    ordered = {language: group[language] for language in config["languages"] if language in group}
    return dict(ordered, **{"x-default": group[ENGLISH]}) if ENGLISH in group else ordered


def home_of(config, language):
    """The address of the home page in LANGUAGE."""
    return next(page["url"] for page in config["pages"] if page.get("group") == "home" and language_of(page) == language)


def check_routes(config):
    """Canonical pages, one page of each group in each language and the only posters of this site."""
    if config["origin"] != ORIGIN:
        raise Refused(f"site.json must use the publisher origin {ORIGIN}")
    languages = config["languages"]
    if next(iter(languages), None) != ENGLISH:
        raise Refused(f"the first language of site.json must be {ENGLISH}, the default one")
    if len({page["url"] for page in config["pages"]}) != len(config["pages"]):
        raise Refused("site.json repeats a page URL")
    for lang, language in languages.items():
        if not language["words"].get("promise") or "{promise}" not in language["words"]["footer"][-1]:
            raise Refused(f"the footer in {lang} does not say what its page runs")
    groups = {}
    for page in config["pages"]:
        url, path, lang = page["url"], page["path"], language_of(page)
        if not re.fullmatch(r"(?:[\w-]+/)*index\.html", path) or path != path.lower() or served(path) != url:
            raise Refused(f"the URL {url} does not match the output path {path}")
        if unicodedata.normalize("NFD", path) != path:
            raise Refused(f"{path} holds an accent, which two systems write in two ways")
        if lang not in languages:
            raise Refused(f"{url} has an unsupported language {lang}")
        spoken = {lang.lower(), lang.split("-")[0]}  # the guide in es-MX may show the photograph of the one in es
        if "film" in page:
            film = config.get("films", {}).get(page["film"])
            if not film or not FILM_ID.fullmatch(film["id"]) or not 1 <= film["seconds"] <= 7200:
                raise Refused(f"{url} names a film that site.json does not describe")
            if page.get("poster") != f"/assets/film-{page['film']}.jpg":
                raise Refused(f"{url} must use the picture of its own film")
        elif "poster" in page and page["poster"] not in {GUIDE_POSTER, *(GUIDE_POSTER.replace(".jpg", f"-{code}.jpg") for code in spoken)}:
            raise Refused(f"{url} must use its own local guide poster, or the one that languages share")
        if "group" in page:
            if lang in groups.setdefault(page["group"], {}):
                raise Refused(f"the group {page['group']} has two pages in {lang}")
            groups[page["group"]][lang] = url
        elif lang != ENGLISH:
            raise Refused(f"{url} is in {lang} and belongs to no group of translations")
    waiting = config.get("not_translated", {})
    for group in waiting:
        if group in IN_EVERY_LANGUAGE or group not in groups or ENGLISH in waiting[group]:
            raise Refused(f"site.json cannot let the group {group} wait for a translation")
    for group, urls in groups.items():
        for lang in languages:
            if lang not in urls and lang not in waiting.get(group, []):
                raise Refused(f"the group {group} has no page in {lang}")
            if lang in urls and lang in waiting.get(group, []):
                raise Refused(f"the group {group} has a page in {lang}, which site.json still waits for")
    if "home" not in groups:
        raise Refused("site.json has no home page")


def search_console(config):
    """The proof file of Google Search Console: its name, and its one line with no line break."""
    name = config.get("search_console")
    if not isinstance(name, str) or not PROOF.fullmatch(name):
        raise Refused(f"site.json names {name!r} as the proof file of Search Console")
    return name, f"google-site-verification: {name}".encode()


def index_now(config):
    """The key file of IndexNow: its name, and the key. The protocol makes the key public."""
    key = config.get("index_now")
    if not isinstance(key, str) or not INDEX_NOW.fullmatch(key):
        raise Refused(f"site.json names {key!r} as the key of IndexNow")
    return f"{key}.txt", key.encode()


def archive_name(skill):
    return f"{skill['name']}-{skill['version']}.tar.gz"


def frontmatter(text):
    """name and description of a SKILL.md, from its leading --- block of `key: value` lines."""
    match = re.match(r"---\n(.*?)\n---\n", text, re.S)
    if not match:
        raise Refused("SKILL.md has no frontmatter")
    fields = dict(re.findall(r"(?m)^([a-z]+): (.+)$", match[1]))
    return fields.get("name", ""), fields.get("description", "")


def skill_files(archive, skill, root):
    """The files of the published skill ARCHIVE, checked against the pin and the skill's source."""
    digest = sha256(archive)
    if digest != skill["sha256"]:
        raise Refused(f"the skill archive is not the published file: sha256 {digest}, site.json pins {skill['sha256']}")
    files = {}
    try:
        with tarfile.open(fileobj=io.BytesIO(archive), mode="r:gz") as bundle:
            for member in bundle.getmembers():
                name = member.name[2:] if member.name.startswith("./") else member.name
                parts = name.rstrip("/").split("/")
                if not name or name.startswith("/") or ".." in parts:
                    raise Refused(f"the skill archive holds an unsafe path: {member.name}")
                if member.isdir():
                    continue
                if not member.isfile():
                    raise Refused(f"the skill archive holds a link or a special file: {member.name}")
                files[name] = bundle.extractfile(member).read()
    except (tarfile.TarError, OSError, EOFError) as error:
        raise Refused(f"the skill archive is not a gzip tar archive: {error}") from error
    if "SKILL.md" not in files:
        raise Refused("the skill archive has no SKILL.md at its root")
    try:
        released = committed_tree(skill["revision"], skill["path"], root)
    except subprocess.CalledProcessError as error:
        raise Refused(f"the skill's release commit {skill['revision']} is not in this clone: fetch it") from error
    if files != released:
        different = sorted(set(files) ^ set(released)) + sorted(p for p in set(files) & set(released) if files[p] != released[p])
        raise Refused(f"the skill archive differs from {skill['path']} at {skill['revision']}: {', '.join(different)}")
    name, description = frontmatter(files["SKILL.md"].decode())
    if name != skill["name"]:
        raise Refused(f"SKILL.md names {name!r}, site.json {skill['name']!r}")
    if not description or len(description) > 1024:
        raise Refused("the skill's description must hold 1 to 1024 characters")
    return files, description


def full_title(config, page):
    return f"{page['title']} · {config['brand']}"


def columns(text):
    """The width of TEXT in a list of results: a Chinese, Japanese or Korean character takes the room
    of two letters, and a sign above or below a letter, as in Thai, takes none."""
    return sum(0 if unicodedata.category(character) == "Mn" else
               2 if unicodedata.east_asian_width(character) in "WF" else 1 for character in text)


def player(config, page, second=None):
    """The address of the player of a film page: in the language of the page, with its subtitles when
    the page is not in English. SECOND starts the film there, for the link of a chapter."""
    film, lang = config["films"][page["film"]], language_of(page)
    options = {"hl": lang}
    if lang != ENGLISH:
        options.update({"cc_lang_pref": film.get("subtitles", {}).get(lang, lang), "cc_load_policy": "1"})
    if second is not None:
        options.update({"start": str(second), "autoplay": "1"})
    return f"{PLAYER}{film['id']}?{urllib.parse.urlencode(options)}"


def film_frame(config, page):
    """The attributes of the one frame of a film page."""
    return {"class": "player", "name": "film", "src": player(config, page), "title": page["title"], "width": "1280", "height": "720",
            "allow": "autoplay; encrypted-media; fullscreen; picture-in-picture", "allowfullscreen": "",
            "referrerpolicy": "strict-origin-when-cross-origin"}


def film_links(config, page):
    """The addresses a film page may link besides those of every page: YouTube, and its chapters."""
    film = config["films"][page["film"]]
    return {f"https://www.youtube.com/watch?v={film['id']}"} | {player(config, page, second) for second in range(film["seconds"])}


def films_language(config, lang):
    """The language whose films a page in LANG shows: its own, or the one that a regional one reads."""
    return lang if "list" in config["film_words"].get(lang, {}) else FRONT_PAGES[lang]


def films_words(config, lang):
    """The sentences around the films in LANG. A regional language changes only some of them."""
    return dict(config["film_words"][films_language(config, lang)], **config["film_words"].get(lang, {}))


def film_address(config, group, lang):
    return next(page["url"] for page in config["pages"] if page.get("group") == group and language_of(page) == lang)


def thumbnail(name):
    return f"/assets/film-{name}-small.webp"


def clock(second):
    return f"{second // 60}:{second % 60:02}"


def film_cards(config, lang, heading, but=None, most=None):
    """The films of a page in LANG, the last one first: the thumbnail, the length and the title of each."""
    spoken, cards = films_language(config, lang), []
    foreign = f' hreflang="{spoken}"' if spoken != lang else ""
    for name in reversed([name for name, film in config["films"].items() if name != but and spoken in film["texts"]]):
        film, text = config["films"][name], config["films"][name]["texts"][spoken]
        width, height = config["thumbnails"][thumbnail(name)]
        cards.append(f'<li class="card film-card">\n<img src="{thumbnail(name)}" width="{width}" height="{height}" loading="lazy" '
                     f'alt="{html.escape(text["picture"])}">\n<{heading}><a href="{html.escape(film_address(config, f"film-{name}", spoken))}"{foreign}>'
                     f'{html.escape(text["title"])}</a></{heading}>\n<p class="film-time">{clock(film["seconds"])}</p>\n</li>')
    return "\n".join(['<ul class="cards">', *cards[:most], "</ul>"]) if cards else ""


def all_films(config, lang, words):
    """The attributes and the words of the link to the list of films, for a page in LANG."""
    spoken = films_language(config, lang)
    return attributes_of({"url": film_address(config, "films", spoken), "lang": spoken}, lang), html.escape(words)


def films_marks(config, lang, body):
    """BODY with {{films}} for the section of the home page that shows the last films, and with
    {{films.line}} for the line of the install page that leads to all of them."""
    if "{{films" not in body:
        return body
    section = line = ""
    if config.get("films"):
        words = films_words(config, lang)
        address, every = all_films(config, lang, words["all"])
        section = "\n".join(['<section class="tint" aria-labelledby="films">', f'<h2 id="films">{html.escape(words["home"])}</h2>',
                             film_cards(config, lang, "h3", most=FILM_CARDS), f'<p class="films-all"><a {address}>{every}</a></p>', "</section>"])
        address, title = all_films(config, lang, words["list"]["title"])
        line = f"<p><a {address}>{title}</a></p>"
    return body.replace("{{films}}", section).replace("{{films.line}}", line)


def product_links(config, lang):
    """The two lists that close a page of films: read and make codes on our site, and its guides."""
    links = config["film_words"][lang]["links"]
    lines = ['<div class="film-links">']
    for heading, group in (("codes", "read"), ("guides", "learn")):
        lines += [f'<section aria-labelledby="{heading}">', f'<h2 id="{heading}">{html.escape(links[heading])}</h2>', "<ul>",
                  *[f'<li><a href="{html.escape(url)}">{html.escape(words)}</a></li>' for words, url in links[group]], "</ul>", "</section>"]
    return "\n".join([*lines, "</div>"])


def store_of(entry, lang):
    """The link of a film to a store, for a page in LANG: the store's own page in that language if it has one."""
    return {"lang": lang, **entry, "url": entry.get("urls", {}).get(lang, entry["url"])}


def said(config, lang, text, linked=()):
    """TEXT for a film page in LANG. In a page read from right to left, a name or a line of code that starts or ends
    with a sign keeps its own direction, as `@scope/name`, `C#` and `scan(photo);` do: the sign would stand on the
    other side. So does a command with a word that becomes a link, one of LINKED: a link of these pages is read on
    its own, and `npm install` would follow the name of the package."""
    if config["languages"][lang].get("dir") != "rtl":
        return html.escape(text, quote=False)
    parts, end = [], 0
    for run in LEFT_TO_RIGHT.finditer(text):
        own, before = run[0].split('"')[0] if text[:run.start()].endswith('"') else run[0], None  # "see sharp": the quotes are not its own
        while own != before:  # what closes the sentence, or a bracket or a quote of the sentence, is not of the code
            before, own = own, own.rstrip(" .,:?!")
            if own.endswith("(") or own.endswith(";") and not re.search(r"[=({]", own) or own.endswith('"') and own.count('"') % 2 \
                    or any(own.endswith(pair[1]) and own.count(pair[1]) > own.count(pair[0]) for pair in ("()", "[]")):
                own = own[:-1]
        if re.search("[A-Za-z]", own) and not (own[0].isalnum() and own[-1].isalnum()) or any(word in own != word for word in linked):
            parts += [html.escape(text[end:run.start()], quote=False), f'<bdi dir="ltr">{html.escape(own, quote=False)}</bdi>']
            end = run.start() + len(own)
    return "".join([*parts, html.escape(text[end:], quote=False)])


def address_language(url, lang):
    """The language of the page at URL: LANG when its address names it, as /fr-FR/ on our site or /pt-br/ in the
    documentation, else the one that it names, and English when it names none."""
    named = re.match(r"https://(?:qrcode-ai[.]com|qrcode-barcode-scanner[.]readthedocs[.]io)/([A-Za-z]{2}(?:-[A-Za-z]{2})?)/", url)
    own = named[1] if named else ENGLISH
    return lang if {"nb": "no"}.get(lang, lang).lower() in (own.lower(), own[:2].lower()) else own


def film_result(config, lang, text):
    """What a film page says after its steps. A last line that gives an address, `Guide: https://…`, as the text on
    YouTube has them, becomes a link with the words of that line."""
    lines = text.split("\n")
    links = [found for line in lines if (found := FILM_ADDRESS.fullmatch(line))]
    told = [line for line in lines if not FILM_ADDRESS.fullmatch(line)]
    return "\n".join([*(f"<p>{said(config, lang, line)}</p>" for line in told), *(["<ul>", *[
        f'<li><a {attributes_of({"url": url, "lang": address_language(url, lang)}, lang)}>{said(config, lang, words)}</a></li>'
        for words, url in (found.groups() for found in links)], "</ul>"] if links else [])])


def film_page(config, page):
    """The body of a film page: the player, the steps, and the words of the film, each of which
    starts the player where they are said, with no script."""
    film, lang = config["films"][page["film"]], language_of(page)
    text, words = film["texts"][lang], config["film_words"][lang]
    frame = " ".join(f'{key}="{html.escape(value)}"' if value else key for key, value in film_frame(config, page).items())
    watch = f'<a href="https://www.youtube.com/watch?v={film["id"]}">\\1</a>'
    say = functools.partial(said, config, lang)
    stores = {word: attributes_of(store_of(entry, lang), lang) for word, entry in film["links"].items()}
    first = say(text["steps"][0], linked=stores)
    for word, store in stores.items():
        word = html.escape(word, quote=False)
        first = first.replace(word, f"<a {store}>{word}</a>", 1)
    more = film_cards(config, lang, "h3", but=page["film"], most=FILM_CARDS)
    address, every = all_films(config, lang, words["all"])
    return "\n".join([
        f'<h1>{say(text["heading"])}</h1>', f'<p class="lead">{say(text["intro"])}</p>',
        # The player and the lines share one block, in which the player stays in view: a line that starts it is seen.
        '<div class="film-stage">', '<div class="film-player">', f"<iframe {frame}></iframe>",
        f'<p class="film-note">{re.sub(r"\[(.+)\]", watch, say(words["player"]))}</p>', "</div>",
        '<section class="guide-results" aria-labelledby="lines">', f'<h2 id="lines">{say(words["lines"])}</h2>',
        f'<p>{say(words["note"])}</p>', '<ol class="film-lines">',
        *[f'<li><a href="{html.escape(player(config, page, second))}" target="film"><span class="film-time">{clock(second)}</span> '
          f"<span>{say(line)}</span></a></li>" for second, line in zip(film["times"], text["lines"])],
        "</ol>", "</section>", "</div>",
        '<section class="film-steps" aria-labelledby="steps">', f'<h2 id="steps">{say(words["steps"])}</h2>', '<ol class="guide-steps">',
        f"<li>{first}</li>", *[f"<li>{say(step)}</li>" for step in text["steps"][1:]], "</ol>",
        f'<div>\n{film_result(config, lang, text["result"])}', f'<p>{say(text["privacy"])}</p>',
        f'<p><a class="guide-action" {next(iter(stores.values()))}>{say(words["install"])}</a></p>\n</div>', "</section>",
        *(['<section class="film-more" aria-labelledby="more">', f'<h2 id="more">{say(words["others"])}</h2>', more,
           f'<p class="films-all"><a {address}>{every}</a></p>', "</section>"] if more else []),
        product_links(config, lang), f'<p class="film-note">{say(text["note"])}</p>'])


def films_page(config, page):
    """The body of the page that lists the films of a language."""
    lang = language_of(page)
    own = config["film_words"][lang]["list"]
    return "\n".join([f'<h1>{html.escape(own["title"], quote=False)}</h1>', f'<p class="lead">{html.escape(own["intro"], quote=False)}</p>',
                      film_cards(config, lang, "h2"), product_links(config, lang)])


def page_metadata(config, page):
    """The icons, and for an indexed page its public URL, its translations and its social card."""
    tags = [("link", {"rel": "icon", "href": ICON, "type": "image/png", "sizes": "96x96"}),
            ("link", {"rel": "apple-touch-icon", "href": TOUCH_ICON})]
    if "url" not in page:
        return [*tags, ("meta", {"name": "robots", "content": "noindex"})]
    address = ORIGIN + page["url"]
    if config.get("canonical_urls"):
        tags.append(("link", {"rel": "canonical", "href": address}))
    for language, url in translations(config, page).items():
        tags.append(("link", {"rel": "alternate", "hreflang": language, "href": ORIGIN + url}))
    language = config["languages"][language_of(page)]
    image = ORIGIN + page.get("poster", language["card"])
    alternative = page.get("poster_alt", language["card_alt"])
    for key, value in {
        "og:type": "video.other" if "film" in page else "article" if "poster" in page else "website", "og:site_name": config["brand"],
        "og:locale": language["locale"], "og:title": page["title"],
        "og:description": page["description"], "og:url": address, "og:image": image,
        "og:image:alt": alternative,
        "twitter:card": "summary_large_image", "twitter:title": page["title"],
        "twitter:description": page["description"], "twitter:image": image, "twitter:image:alt": alternative,
    }.items():
        attribute = "property" if key.startswith("og:") else "name"
        tags.append(("meta", {attribute: key, "content": value}))
    return tags


def structured_data(config, page):
    """The JSON-LD of an indexed page: who publishes it, what the scanner is and where the page sits.

    Each value is on the page or in site.json. It holds no rating, no review and no price."""
    address, language = ORIGIN + page["url"], language_of(page)
    home, product = ORIGIN + home_of(config, language), config["languages"][language]["product"]
    publisher = {"@type": "Organization", "@id": f"{PRODUCT_SITE}/#organization", "name": config["brand"],
                 "url": f"{PRODUCT_SITE}/", "logo": ORIGIN + TOUCH_ICON,
                 "sameAs": [REPOSITORY.rsplit("/", 1)[0]]}
    site = {"@type": "WebSite", "@id": f"{home}#website", "url": home, "name": product,
            "inLanguage": language, "publisher": {"@id": publisher["@id"]}}
    about = {"@type": "WebPage", "@id": f"{address}#page", "url": address, "name": page["title"],
             "description": page["description"], "inLanguage": language, "isPartOf": {"@id": site["@id"]}}
    graph = [publisher, site, about]
    if page.get("group") == "home":
        site["description"] = page["description"]
        about["about"] = {"@id": f"{REPOSITORY}#code"}
        graph.append({"@type": "SoftwareSourceCode", "@id": f"{REPOSITORY}#code", "name": config["product"],
                      "description": page["description"], "codeRepository": REPOSITORY,
                      "programmingLanguage": "Rust", "license": f"{ORIGIN}/terms/",
                      "image": ORIGIN + config["languages"][language]["card"], "author": {"@id": publisher["@id"]}})
    else:
        if "film" in page:
            film = config["films"][page["film"]]
            about["mainEntity"] = {"@id": f"{address}#film"}
            graph.append({"@type": "VideoObject", "@id": f"{address}#film", "name": page["title"],
                          "description": page["description"], "thumbnailUrl": [ORIGIN + page["poster"]],
                          "uploadDate": film["published"], "duration": f"PT{film['seconds']}S",
                          "embedUrl": PLAYER + film["id"], "inLanguage": film["lang"],
                          "publisher": {"@id": publisher["@id"]}})
        elif "poster" in page:
            about.update({"@type": "TechArticle", "headline": page["title"], "image": ORIGIN + page["poster"],
                          "author": {"@id": publisher["@id"]}, "publisher": {"@id": publisher["@id"]}})
        way = [(product, home), (page["title"], address)]
        if "film" in page:
            way.insert(1, (config["film_words"][language]["list"]["title"], ORIGIN + film_address(config, "films", language)))
        elif page.get("group") == "films":
            about.update({"@type": "CollectionPage", "mainEntity": {"@type": "ItemList", "itemListElement": [
                {"@type": "ListItem", "position": place, "url": ORIGIN + film["url"], "name": film["title"]}
                for place, film in enumerate(reversed([film for film in config["pages"] if "film" in film and language_of(film) == language]), 1)]}})
        graph.append({"@type": "BreadcrumbList", "itemListElement": [
            {"@type": "ListItem", "position": place, "name": name, "item": item} for place, (name, item) in enumerate(way, 1)]})
    text = json.dumps({"@context": "https://schema.org", "@graph": graph}, ensure_ascii=False)
    return text.replace("<", "\\u003c")


def on_this_page(body):
    """The links to the sections of a long page, from its <h2 id> headings."""
    return "".join(f'<li><a href="#{anchor}">{name}</a></li>\n'
                   for anchor, name in re.findall(r'<h2 id="([a-z0-9-]+)">([^<]+)</h2>', body))


def language_links(config, page):
    """The menu of languages: this page in each language or, for a page in English only, the home."""
    addresses = translations(config, page)
    return [(language, addresses.get(language) or home_of(config, language), record["name"])
            for language, record in config["languages"].items()]


def language_menu(config, page):
    """The menu in the header. <details> opens it with a click, a tap or the keyboard, with no script."""
    lang = language_of(page)
    record = config["languages"][lang]
    lines = [f'<nav class="languages" aria-label="{html.escape(record["words"]["language"])}">', "<details>",
             f'<summary><span class="sign" aria-hidden="true">文A</span> '
             f'<span class="said">{html.escape(record["words"]["language"])}: </span>{html.escape(record["name"].partition(" (")[0])}</summary>',
             "<ul>"]
    for language, url, name in language_links(config, page):
        current = ' aria-current="true"' if language == lang else ""
        lines.append(f'<li><a href="{html.escape(url)}" hreflang="{language}" lang="{language}"{current}>'
                     f'{html.escape(name)}</a></li>')
    return [*lines, "</ul>", "</details>", "</nav>"]


def demos(config):
    """The addresses of the online demo, one for each language that has its own."""
    return list(dict.fromkeys(language["demo"]["url"] for language in config["languages"].values()))


def attributes_of(entry, lang):
    """The attributes of a link to ENTRY of site.json, {url, lang, words…}, in a page in LANG."""
    spoken = f' hreflang="{entry["lang"]}"' if entry["lang"] != lang else ""
    return f'href="{html.escape(entry["url"])}"{spoken}'


def named_links(body, language, lang):
    """BODY with the links that site.json holds once per language: {{demo}} stands for the attributes
    of the link to the demo and {{demo.button}} for its words, and so on for {{python_docs}}."""
    for name in NAMED_LINKS:
        for key, value in language.get(name, {}).items():
            body = body.replace(f"{{{{{name}.{key}}}}}", html.escape(value))
        if name in language:
            body = body.replace(f"{{{{{name}}}}}", attributes_of(language[name], lang))
    return body


def language_pictures(body, language, shown):
    """BODY with the pictures that site.json holds for the language: {{market}} stands for the file,
    the size and the description of one, {{market.original}} for the address of its original,
    {{market.ean13}} for the text of a code in it and {{market.ean13.format}} for its format."""
    for name, entry in language.get("pictures", {}).items():
        facts = shown[entry["src"]]
        width, height = facts["size"]
        words = {name: f'src="{entry["src"]}" width="{width}" height="{height}" alt="{html.escape(entry["alt"])}"',
                 f"{name}.original": f"{RAW}/main/{facts['from']}"}
        for code in facts["codes"]:
            words[f"{name}.{code['symbology']}"] = html.escape(code["text"])
            words[f"{name}.{code['symbology']}.format"] = html.escape(code["format"])
        for key, value in words.items():
            body = body.replace(f"{{{{{key}}}}}", value)
    return body


def promise_of(config, page):
    """The last sentence of the footer: what this page runs. A film page has a player, and the pages of the
    Joomla module have the module: each has its own scripts."""
    lang = language_of(page)
    if "module" in page:
        return page["module"]["footer"]
    return config["film_words"][lang]["footer"] if "film" in page else config["languages"][lang]["words"]["promise"]


def layout(config, page, body):
    """One page of the site: the shared head, header and footer around the body fragment."""
    def nav(other):
        current = ' aria-current="page"' if other["url"] == page.get("url") else ""
        return f'<li><a href="{html.escape(other["url"])}"{current}>{html.escape(other["nav"])}</a></li>'
    lang = language_of(page)
    language = config["languages"][lang]
    words = language["words"]
    if "film" in page:
        kind = "guide film-page"
    elif page.get("group") == "films":
        kind = "guide films-page"
    elif "module" in page:
        kind = "home module-page"
    elif "poster" in page:
        kind = "guide"
    elif "url" not in page:
        kind = "lost"
    else:
        kind = "home" if page.get("group") == "home" else "reference"
    metadata = []
    for tag, attributes in page_metadata(config, page):
        rendered = " ".join(f'{key}="{html.escape(value)}"' for key, value in attributes.items())
        metadata.append(f"<{tag} {rendered}>")
    if "url" in page:
        metadata.append(f'<script type="{DATA}">{structured_data(config, page)}</script>')
    places = {"product": html.escape(language["product"]), "brand": html.escape(config["brand"]),
              "repository": REPOSITORY, "folder": f"{REPOSITORY}/tree/main/{SOURCE}", "source": SOURCE,
              "readme": f"{REPOSITORY}/blob/main/docs/readme/README.{FRONT_PAGES.get(lang, lang)}.md",
              "website": f"{PRODUCT_SITE}/{language['regions'][0]}", "promise": html.escape(promise_of(config, page), quote=False)}
    demo = language["demo"]
    own = module_parts(config, page) if "tag" in page else {}
    body = module_marks(config, page, body) if own else body
    body = language_pictures(named_links(films_marks(config, lang, body.strip()), language, lang), language, config["shown"])
    direction = f' dir="{language["dir"]}"' if "dir" in language else ""
    if "{{" in body:
        raise Refused(f"{page['source']} holds a name in braces that the stage program does not know")
    if kind == "reference":
        body = "\n".join([f'<nav class="contents" aria-label="{html.escape(words["contents"])}">', "<ul>",
                          on_this_page(body).rstrip(), "</ul>", "</nav>", '<div class="text">', body, "</div>"])
    return "\n".join([
        "<!doctype html>",
        f'<html lang="{lang}"{direction}>',
        "<head>",
        '<meta charset="utf-8">',
        *([own["policy"]] if own else []),
        '<meta name="viewport" content="width=device-width, initial-scale=1">',
        '<meta name="color-scheme" content="light dark">',
        f"<title>{html.escape(full_title(config, page))}</title>",
        f'<meta name="description" content="{html.escape(page["description"])}">',
        *metadata,
        '<link rel="stylesheet" href="/assets/site.css">',
        *([own["tags"]] if own else []),
        "</head>",
        f'<body class="{kind}">',
        f'<a class="skip" href="#main">{html.escape(words["skip"])}</a>',
        "<header>",
        f'<p class="brand"><a href="{html.escape(home_of(config, lang))}"><img src="{ICON}" alt="" width="96" height="96"> '
        f'<span>{html.escape(language.get("short", language["product"]))}</span></a></p>',  # one line at 1100 px
        f'<nav class="site" aria-label="{html.escape(words["site"])}">',
        "<ul>",
        *[nav(other) for other in config["pages"] if other.get("nav") and language_of(other) == lang],
        f'<li><a class="demo" {attributes_of(demo, lang)}>{html.escape(demo["menu"])}</a></li>',
        "</ul>",
        "</nav>",
        *language_menu(config, page),
        "</header>",
        '<main id="main">',
        body,
        "</main>",
        "<footer>",
        *[f"<p>{line.format(**places)}</p>" for line in words["footer"]],
        "</footer>",
        "</body>",
        "</html>",
        "",
    ])


def sitemap(config):
    """The indexed pages with their translations, then those that other repositories deploy under this
    origin: the demo, and the pages of `beside`."""
    lines = ['<?xml version="1.0" encoding="UTF-8"?>',
             '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml"'
             + (' xmlns:video="http://www.google.com/schemas/sitemap-video/1.1">' if config.get("films") else ">")]
    for page in config["pages"]:
        lines += ["<url>", f"<loc>{html.escape(ORIGIN + page['url'])}</loc>"]
        lines += [f'<xhtml:link rel="alternate" hreflang="{language}" href="{html.escape(ORIGIN + url)}"/>'
                  for language, url in translations(config, page).items()]
        if "film" in page:
            film = config["films"][page["film"]]
            lines += ["<video:video>", f"<video:thumbnail_loc>{ORIGIN}{page['poster']}</video:thumbnail_loc>",
                      f"<video:title>{html.escape(page['title'])}</video:title>",
                      f"<video:description>{html.escape(page['description'])}</video:description>",
                      f"<video:player_loc>{PLAYER}{film['id']}</video:player_loc>",
                      f"<video:duration>{film['seconds']}</video:duration>",
                      f"<video:publication_date>{film['published']}</video:publication_date>", "</video:video>"]
        lines.append("</url>")
    for url in [*demos(config), *config.get("beside", [])]:
        if not url.startswith(f"{ORIGIN}/"):
            raise Refused(f"{url} is not an address of {ORIGIN}: a sitemap names its own site only")
        lines += ["<url>", f"<loc>{html.escape(url)}</loc>", "</url>"]
    lines += ["</urlset>", ""]
    return "\n".join(lines)


def addresses(listed):
    """The addresses of the sitemap LISTED, one on each line: the plain form of the same list, which a
    search engine reads without its translations. The pages name those themselves."""
    return "".join(f"{html.unescape(url)}\n" for url in re.findall(r"<loc>([^<]+)</loc>", listed))


class Page(html.parser.HTMLParser):
    """The tags, ids, links and stylesheets of one page, and what breaks the site's rules."""

    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.problems, self.ids, self.links, self.counts = [], set(), [], {}
        self.lang = self.dir = self.charset = self.viewport = self.scheme = None
        self.title, self.description, self.in_title, self.stylesheets = "", "", False, []
        self.metadata, self.images, self.data, self.in_data = [], [], [], False
        self.menu, self.in_menu, self.frames = [], False, []
        # The prose, one text for each block: what is code or marked lang="en" stands apart.
        self.prose, self.block, self.open, self.names, self.name = [], "", [], [], ""

    def end_block(self):
        text = " ".join(self.block.split())
        if text:
            self.prose.append(text)
        self.block = ""

    def quiet(self):
        """What the text at this point is: "code", "name" for lang="en" on another page, or None."""
        return next((kind for _, kind in reversed(self.open) if kind), None)

    def handle_starttag(self, tag, attrs):
        attributes = dict(attrs)
        if tag not in INLINE_TAGS and tag != "code":
            self.end_block()
        if tag not in VOID_TAGS:
            kind = "code" if tag in ("code", "pre", "script") else None
            if attributes.get("lang") == ENGLISH and tag != "html" and self.lang != ENGLISH:
                kind = "name"
            self.open.append((tag, kind))
        for name in ("alt", "aria-label", "title"):
            if attributes.get(name) and self.quiet() != "name":
                self.prose.append(attributes[name])
        if tag == "nav":
            self.in_menu = attributes.get("class") == "languages"
        elif tag == "a" and self.in_menu:
            self.menu.append([attributes.get("hreflang"), attributes.get("href"), ""])
        self.counts[tag] = self.counts.get(tag, 0) + 1
        if len(attributes) != len(attrs):
            self.problems.append(f"duplicate attributes on <{tag}>")
        if tag == "script" and attributes == {"type": DATA}:
            self.data.append("")
            self.in_data = True
        elif tag == "iframe":
            self.frames.append({name: value or "" for name, value in attrs})  # check_pages compares it
        elif tag in FORBIDDEN_TAGS:
            self.problems.append(f"a <{tag}> element")
        for name, _ in attrs:
            if name.startswith("on") or name in ("style", "srcset", "formaction", "background") or (name == "src" and tag not in ("img", "iframe")):
                self.problems.append(f"a {name} attribute on <{tag}>")
        if "id" in attributes:
            self.ids.add(attributes["id"])
        if tag == "html":
            self.lang, self.dir = attributes.get("lang"), attributes.get("dir")
        elif tag == "meta":
            name = attributes.get("name") or ""
            if (attributes.get("property") or "").startswith("og:") or name.startswith("twitter:") or name == "robots":
                self.metadata.append((tag, attributes))
            if name == "description":
                self.description = attributes.get("content") or ""
            if "charset" in attributes:
                self.charset = (attributes["charset"] or "").lower()
            if "http-equiv" in attributes:
                self.problems.append("a <meta http-equiv>")
            if attributes.get("name") == "viewport":
                self.viewport = attributes.get("content")
            if attributes.get("name") == "color-scheme":
                self.scheme = attributes.get("content")
        elif tag == "link":
            if attributes.get("rel") == "stylesheet":
                self.stylesheets.append(attributes.get("href"))
            elif attributes.get("rel") in ("canonical", "alternate", "icon", "apple-touch-icon"):
                self.metadata.append((tag, attributes))
            else:
                self.problems.append(f"a <link rel={attributes.get('rel')!r}>")
        elif tag == "img":
            self.images.append(attributes)
        elif tag == "a":
            if "href" not in attributes or not attributes["href"]:
                self.problems.append("a link without an address")
            else:
                self.links.append(attributes["href"])
        elif tag == "title":
            self.in_title = True

    def handle_endtag(self, tag):
        while self.open and any(name == tag for name, _ in self.open):
            name, kind = self.open.pop()
            if kind == "name" and self.quiet() != "name":
                self.names.append(" ".join(self.name.split()))
                self.name = ""
            if name == tag:
                break
        if tag not in INLINE_TAGS and tag != "code":
            self.end_block()
        if tag == "nav":
            self.in_menu = False
        if tag == "title":
            self.in_title = False
        elif tag == "script":
            self.in_data = False

    def handle_data(self, data):
        if self.quiet() is None:
            self.block += data
        elif self.quiet() == "name":
            self.name += data
        if self.in_menu and self.menu and self.open and self.open[-1][0] == "a":
            self.menu[-1][2] += data
        if self.in_title:
            self.title += data
        elif self.in_data:
            self.data[-1] += data


@functools.lru_cache(maxsize=4096)
def parse(text):
    """The page in TEXT. The same text gives the same object, which no check changes. The self-test checks
    the whole site many times: the cache holds more pages than the site, or each check reads them all again."""
    page = Page()
    page.feed(text)
    page.close()
    return page


def served(path):
    """The URL path a staged file is served at, percent-encoded."""
    path = urllib.parse.quote(path)
    if path == "index.html":
        return "/"
    if path.endswith("/index.html"):
        return "/" + path[: -len("index.html")]
    return "/" + path


def target_of(url, files):
    """The staged file an absolute path of this site names, or None."""
    path = urllib.parse.unquote(url.lstrip("/"))
    if path == "" or path.endswith("/"):
        path += "index.html"
    return path if path in files else None


@functools.lru_cache
def engine_urls(urls, commit, root):
    """The URLS that appear in a file of this repository at COMMIT, outside distribution/publisher
    and this program (whose self-test names addresses that must be refused)."""
    if not urls:
        return set()
    patterns = [argument for url in sorted(urls) for argument in ("-e", url)]
    try:
        lines = git("grep", "-I", "-h", "-F", *patterns, commit, "--", ".", f":(exclude){SOURCE}",
                    f":(exclude){PROGRAM}", root=root)
    except subprocess.CalledProcessError as error:
        if error.returncode == 1:
            return set()
        raise
    found = set()
    for line in html.unescape(lines.decode(errors="replace")).splitlines():
        found.update(match.rstrip(".,;:!?*") for match in URL.findall(line))
    return found & urls


@functools.lru_cache(maxsize=4)
def paths(commit, root):
    """Every file and folder of COMMIT."""
    return frozenset(git("ls-tree", "-r", "-t", "-z", "--name-only", commit, root=root).decode().split("\0")) - {""}


def exists(commit, path, root):
    return path.rstrip("/") in paths(commit, root)


@functools.lru_cache(maxsize=None)
def integration_folders(commit, root):
    """The folders under integrations/ at COMMIT."""
    listing = git("ls-tree", "-d", "--name-only", commit, "integrations/", root=root).decode()
    return frozenset(line.split("/", 1)[1] for line in listing.splitlines() if line.startswith("integrations/"))


def check_integrations(parsed, config, commit, root):
    """Every folder under integrations/ is linked from the index and has a privacy note, or is a part."""
    covered, parts = config.get("integrations", {}), config.get("integration_parts", {})
    folders = integration_folders(commit, root)
    for folder in sorted(set(covered) & set(parts)):
        raise Refused(f"site.json names integrations/{folder} both as an integration and as a part")
    for folder in sorted(folders - set(covered) - set(parts)):
        raise Refused(f"integrations/{folder} is neither an integration of site.json nor one of its parts")
    for folder in sorted((set(covered) | set(parts)) - folders):
        raise Refused(f"site.json names integrations/{folder}, which is not in this repository at {commit}")
    links = set(parsed["index.html"].links)
    notes = parsed["privacy/index.html"].ids
    for folder, anchor in sorted(covered.items()):
        if f"{REPOSITORY}/tree/main/integrations/{folder}" not in links:
            raise Refused(f"index.html does not link integrations/{folder}")
        if anchor not in notes:
            raise Refused(f"privacy/index.html has no note {anchor} for integrations/{folder}")


def check_images(page, definition, files):
    """What breaks the picture rules on one parsed page: local files, true sizes, text alternatives."""
    problems = []
    if not page.images or page.images[0] != {"src": ICON, "alt": "", "width": "96", "height": "96"}:
        problems.append("the first picture is not the site's icon")
    images, poster = page.images[1:], definition.get("poster")
    if "film" in definition:  # its poster is in the player: the page shows the thumbnails of other films only
        poster = None
        if not {image.get("src") for image in images} <= {f"/{path}" for path in files if re.fullmatch(r"assets/film-[a-z0-9-]+-small[.]webp", path)} - {thumbnail(definition["film"])}:
            problems.append("a picture besides the player and the thumbnails of other films")
    if poster and len(images) != 1:
        problems.append("a <img> element besides the declared guide poster or a missing guide poster")
    for image in images:
        source = image.get("src") or ""
        if poster and source != poster:
            problems.append("an image does not name this guide's local poster")
        if not (image.get("alt") or "").strip():
            problems.append(f"the picture {source} without alt text")
        if not source.startswith("/assets/") or source[1:] not in files:
            problems.append(f"the picture {source} is not a file of assets/")
            continue
        size = picture_size(source, files[source[1:]])
        if (image.get("width"), image.get("height")) != tuple(str(side) for side in size):
            problems.append(f"the picture {source} is {size[0]} by {size[1]}, the page says otherwise")
    return problems


def check_site(parsed, files, config):
    """What only the whole site shows: repeated texts, pages and pictures nothing leads to."""
    skill = config["skill"]
    for name, texts in (("title", [page.title for page in parsed.values()]),
                        ("description", [page.description for page in parsed.values()])):
        for text in sorted({text for text in texts if texts.count(text) > 1}):
            raise Refused(f"two pages share the {name} {text!r}")
    for definition in config["pages"]:
        others = [page for path, page in parsed.items() if path not in (definition["path"], "404.html")]
        if definition["url"] != "/" and not any(definition["url"] in page.links for page in others):
            raise Refused(f"no page links {definition['url']}")
    for sentence in config.get("kept_in_english", {}):
        if not any(sentence in page.names for page in parsed.values()):
            raise Refused(f"site.json keeps a sentence in English, but no page shows {sentence!r}")
    cards = {language["card"] for language in config["languages"].values()}
    shown = {image.get("src") for page in parsed.values() for image in page.images} | {ICON, TOUCH_ICON} | cards
    for path in sorted(set(config["pictures"]) - {name[1:] for name in shown if name}):
        raise Refused(f"no page shows {path}")
    for card in sorted(cards):
        if picture_size(card, files[card[1:]]) != CARD_SIZE:
            raise Refused(f"{card[1:]} is not {CARD_SIZE[0]} by {CARD_SIZE[1]}")
    index = files["index.html"].decode()
    if skill["release"] not in parsed["index.html"].links or f"skill {skill['version']}" not in index:
        raise Refused(f"index.html does not name the skill {skill['version']} and link its release")


def check_translations(parsed, config):
    """What the staged pages say of their translations: each names a page in every language that has
    one, itself included, and each of those pages names the same ones back."""
    named = {}
    for path, page in parsed.items():
        links = [attributes for tag, attributes in page.metadata if tag == "link" and attributes.get("rel") == "alternate"]
        group = {attributes.get("hreflang"): attributes.get("href") for attributes in links}
        if len(group) != len(links):
            raise Refused(f"{path} names two pages for one language")
        named[ORIGIN + served(path)] = (path, page.lang, group)
    grouped = {page["path"]: translations(config, page) for page in config["pages"] if "group" in page}
    for address, (path, lang, group) in named.items():
        if not group and path not in grouped:
            continue
        for language in grouped.get(path, ()):
            if language not in group:
                raise Refused(f"{path} names no translation for {language}")
        for language, target in group.items():
            if target not in named:
                raise Refused(f"{path} names {target}, which is no page of the site")
            other, spoken, _ = named[target]
            if language != "x-default" and spoken != language:
                raise Refused(f"{path} names {other} as its page in {language}, which is in {spoken}")
        if group.get(lang) != address or group["x-default"] != group[ENGLISH]:
            raise Refused(f"{path} does not name itself, or not English as the default")
    for path, _, group in named.values():
        for other, _, back in (named[target] for target in group.values()):
            if back != group:
                raise Refused(f"{path} names {other} as a translation, which does not name it back")


@functools.lru_cache(maxsize=4096)
def left_in_english(page, kept=()):
    """The sentences of a parsed page in another language that are still in English, but the KEPT ones."""
    words = ENGLISH_WORDS - SHARED_WITH_ENGLISH.get(page.lang, set())
    texts = [page.title, page.description, *page.prose]
    texts += [attributes["content"] for tag, attributes in page.metadata if tag == "meta" and attributes.get("content")]
    left = [sentence.strip() for text in texts for sentence in re.split(r"(?<=[.!?:;])\s+|(?<=[。！？])", text)
            if len(words & set(re.findall(r"[^\W\d_]+", sentence.lower()))) > 1]
    return left + [name for name in page.names if len(name.split()) > LONGEST_ENGLISH_NAME and name not in kept]


def check_language(page, definition, config):
    """What breaks the rules of a translated site on one parsed page."""
    lang = language_of(definition)
    language = config["languages"][lang]
    problems = []
    if page.lang != lang:
        problems.append("wrong language on <html>")
    if page.dir != language.get("dir"):
        problems.append("wrong writing direction on <html>")
    if [tuple(link) for link in page.menu] != language_links(config, definition):
        problems.append("the menu of languages differs from site.json")
    for link in page.links:
        if link == PRODUCT_SITE or link.startswith(f"{PRODUCT_SITE}/"):
            region = link[len(PRODUCT_SITE):].strip("/").split("/")[0]
            if region not in language["regions"]:
                problems.append(f"the link {link} does not open the pages of {PRODUCT_SITE} in {language['name']}")
    if lang != ENGLISH:
        problems += [f"left in English: {sentence!r}" for sentence in left_in_english(page, tuple(config.get("kept_in_english", ())))]
    return problems


def check_footer(page, definition, config):
    """The last words of a page say what it runs: check_pages verifies the player of a film and the module."""
    if page.prose and page.prose[-1].endswith(" ".join(promise_of(config, definition).split())):
        return []
    return ["the footer does not say truly whether this page runs scripts"]


def check_pages(files, config, commit, root):
    """Every rule of the site's pages, over the staged FILES."""
    pages = {page["path"]: page for page in pages_of(config)}
    pages["404.html"] = config["not_found"]
    parsed = {path: parse(ordinary(config, page, files[path].decode())) for path, page in pages.items()}
    check_translations(parsed, config)
    external = set()
    for path, page in parsed.items():
        where = f"{path}"
        problems = list(page.problems)
        definition = pages[path]
        problems += check_language(page, definition, config)
        if page.metadata != page_metadata(config, definition):
            problems.append("canonical, alternate or social metadata differs from site.json")
        if page.data != ([structured_data(config, definition)] if "url" in definition else []):
            problems.append("the structured data differs from site.json")
        problems += check_images(page, definition, files)
        if page.frames != ([film_frame(config, definition)] if "film" in definition else []):
            problems.append("an <iframe> element that is not the one player of a film page")
        problems += check_footer(page, definition, config)
        if "url" in definition and columns(page.title) not in TITLE_LENGTH:
            problems.append(f"a title of {columns(page.title)} columns")
        if "url" in definition and columns(page.description) not in DESCRIPTION_LENGTH:
            problems.append(f"a description of {columns(page.description)} columns")
        products = sum(link == PRODUCT_SITE or link.startswith(f"{PRODUCT_SITE}/") for link in page.links)
        if products > MOST_PRODUCT_LINKS:
            problems.append(f"{products} links to {PRODUCT_SITE}")
        if page.charset != "utf-8":
            problems.append("no <meta charset=\"utf-8\">")
        if not page.viewport or "width=device-width" not in page.viewport:
            problems.append("no viewport declaration")
        if page.scheme != "light dark":
            problems.append("no color-scheme declaration for light and dark")
        if page.title != full_title(config, definition) or page.description != definition["description"]:
            problems.append("the title or the description differs from site.json")
        if page.counts.get("h1") != 1:
            problems.append(f"{page.counts.get('h1', 0)} <h1> elements instead of one")
        if page.counts.get("main") != 1 or "main" not in page.ids:
            problems.append("no single <main id=\"main\">")
        if page.stylesheets != ["/assets/site.css"]:
            problems.append(f"stylesheets {page.stylesheets} instead of the one /assets/site.css")
        own_film = film_links(config, definition) if "film" in definition else ()
        for link in page.links:
            address, _, anchor = link.partition("#")
            if link.startswith("#"):
                if anchor not in page.ids:
                    problems.append(f"the anchor {link} names no id of the page")
            elif link.startswith("/") and not link.startswith("//"):
                target = target_of(address, files)
                if target is None:
                    problems.append(f"the link {link} names no file of the site")
                elif anchor and (target not in parsed or anchor not in parsed[target].ids):
                    problems.append(f"the link {link} names no id of {target}")
            elif link in own_film:
                continue
            elif link.startswith("https://"):
                external.add(address if not anchor else link)
            else:
                problems.append(f"the link {link} is neither a path of this site nor an https address")
        if problems:
            raise Refused(f"{where}: {'; '.join(problems)}")
    check_site(parsed, files, config)
    check_integrations(parsed, config, commit, root)
    allowed = config.get("links_read_outside_the_engine", {})
    for url in sorted(set(allowed) - external):
        raise Refused(f"site.json lists {url} as read outside the engine, but no page links it")
    prefix = f"{REPOSITORY}/"
    unread = external - set(allowed) - {config["skill"]["release"], config["joomla"].release["page"]}
    found = engine_urls(frozenset(unread), commit, root)
    for url in sorted(unread):
        own = re.match(f"(?:{re.escape(prefix)}(?:blob|tree)|{re.escape(RAW)})/main/([^#?]+)$", url)
        if own:
            if not exists(commit, own[1], root):
                raise Refused(f"the link {url} names a path that is not in this repository at {commit}")
        elif url not in found:
            raise Refused(f"the link {url} appears in no file of this repository outside {SOURCE}")
    return sorted(external)


def check_css(text):
    for needle in ("@import", "url(", "@font-face", "expression("):
        if needle in text.lower():
            raise Refused(f"site.css uses {needle}: the stylesheet loads nothing")


def staged(revision, archive, package, root=ROOT):
    """The whole tree of the publisher site for REVISION, the skill ARCHIVE and the Joomla PACKAGE, as {path: bytes}."""
    commit = commit_of(revision, root)
    source, config = source_of(commit, root)
    skill = config["skill"]
    module = config["joomla"] = module_of(config, package, module_release(commit, root))
    files = {module_file(config, module.release): package, f"assets/{MODULE_SCRIPT}": source[MODULE_SCRIPT], **module.media()}
    for page in pages_of(config):
        body = film_page(config, page) if "film" in page else films_page(config, page) if page.get("group") == "films" \
            else source[page["source"]].decode()
        files[page["path"]] = layout(config, page, body).encode()
        if "poster" in page:
            poster = page["poster"][1:]
            files[poster] = source[poster]
    files.update({path: source[path] for path in config["pictures"]})
    missing = config["not_found"]
    files["404.html"] = layout(config, missing, source[missing["source"]].decode()).encode()
    files["favicon.ico"] = source["assets/favicon.ico"]
    files["robots.txt"] = ("User-agent: *\nAllow: /\n\n"
                           f"Sitemap: {ORIGIN}/sitemap.xml\nSitemap: {ORIGIN}/sitemap.txt\n").encode()
    listed = sitemap(config)
    files["sitemap.xml"] = listed.encode()
    files["sitemap.txt"] = addresses(listed).encode()
    proof, line = search_console(config)
    files[proof] = line
    key_file, key = index_now(config)
    files[key_file] = key
    files["assets/site.css"] = source["site.css"]
    files["README.md"] = source["REPOSITORY.md"]
    for path, data in source.items():
        if path.startswith("mirror/"):
            files[".github/workflows/" + path[len("mirror/"):]] = data
    try:
        files["LICENSE"] = committed(commit, "LICENSE", root)
    except subprocess.CalledProcessError as error:
        raise Refused(f"LICENSE is missing at {commit}") from error
    files[".nojekyll"] = b""
    members, description = skill_files(archive, skill, root)
    published = f".well-known/agent-skills/{archive_name(skill)}"
    files[published] = archive
    discovery = {"$schema": DISCOVERY_SCHEMA, "skills": [{
        "name": skill["name"], "type": "archive", "description": description,
        "url": "/" + published, "digest": f"sha256:{sha256(archive)}"}]}
    files[".well-known/agent-skills/index.json"] = (json.dumps(discovery, indent=2) + "\n").encode()
    order = ["SKILL.md"] + sorted(path for path in members if path != "SKILL.md")
    legacy = {"skills": [{"name": skill["name"], "description": description, "files": order}]}
    files[".well-known/skills/index.json"] = (json.dumps(legacy, indent=2) + "\n").encode()
    for path, data in members.items():
        files[f".well-known/skills/{skill['name']}/{path}"] = data
    check_css(files["assets/site.css"].decode())
    check_pages(files, config, commit, root)
    record = {"schema": SCHEMA, "engine": {"repository": REPOSITORY, "revision": commit},
              "skill": {"archive": skill["archive"], "sha256": skill["sha256"], "revision": skill["revision"]},
              "joomla": {"archive": module.release["url"], "sha256": module.release["sha256"], "version": module.version},
              "files": {path: sha256(data) for path, data in sorted(files.items())}}
    files["SOURCE.json"] = (json.dumps(record, indent=2) + "\n").encode()
    return files


def stage(revision, archive, package, out, root=ROOT):
    out = pathlib.Path(out)
    if out.exists() and any(out.iterdir()):
        raise Refused(f"{out} is not empty")
    files = staged(revision, archive, package, root)
    for path, data in files.items():
        target = out / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
    return json.loads(files["SOURCE.json"])["engine"]["revision"], len(files)


def record_of(directory):
    try:
        record = json.loads((directory / "SOURCE.json").read_text(encoding="utf-8"))
        if record["schema"] != SCHEMA or record["engine"]["repository"] != REPOSITORY:
            raise ValueError("another schema or repository")
        record["engine"]["revision"], record["files"].items()
    except (OSError, ValueError, KeyError, TypeError, AttributeError) as error:
        raise Refused(f"SOURCE.json is not a stage record: {error}") from error
    return record


def verify(directory, root=ROOT):
    directory = pathlib.Path(directory)
    revision = record_of(directory)["engine"]["revision"]
    commit = commit_of(revision, root)
    _, config = source_of(commit, root)
    archives = [f".well-known/agent-skills/{archive_name(config['skill'])}", module_file(config, module_release(commit, root))]
    for path in archives:
        if not (directory / path).is_file():
            raise Refused(f"missing {path}")
    expected = staged(revision, *[(directory / path).read_bytes() for path in archives], root)
    present = {path.relative_to(directory).as_posix(): path for path in directory.rglob("*")
               if path.is_file() and ".git" not in path.relative_to(directory).parts[:1]}
    problems = [f"missing {path}" for path in sorted(set(expected) - set(present))]
    problems += [f"not from the stage: {path}" for path in sorted(set(present) - set(expected))]
    problems += [f"differs from the stage: {path}" for path in sorted(set(expected) & set(present))
                 if present[path].read_bytes() != expected[path]]
    if problems:
        raise Refused("; ".join(problems))
    return revision, len(expected)


def readback(directory, origin, receipt=None, opener=urllib.request.urlopen):
    """Read every served file of the tree in DIRECTORY from ORIGIN: same bytes, a fitting type."""
    directory = pathlib.Path(directory)
    record = record_of(directory)
    origin = origin.rstrip("/")
    results, problems = [], []
    for path in sorted(record["files"]):
        if path in NOT_SERVED or path.startswith(".github/"):
            continue
        url = origin + served(path)
        request = urllib.request.Request(url, headers={"Accept-Encoding": "identity", "User-Agent": NAME})
        try:
            with opener(request, timeout=30) as response:
                body, kind = response.read(), (response.headers.get("Content-Type") or "").split(";")[0].strip()
                status = response.status
        except urllib.error.HTTPError as error:
            body, kind, status = b"", "", error.code
        except (urllib.error.URLError, OSError) as error:
            problems.append(f"{url}: {error}")
            continue
        suffix = pathlib.PurePosixPath(path).suffix
        wanted = SERVED_TYPES.get(suffix)
        same = status == 200 and sha256(body) == record["files"][path]
        if not same:
            problems.append(f"{url}: HTTP {status}, {'other bytes' if status == 200 else 'no file'}")
        elif wanted and kind not in wanted:
            problems.append(f"{url}: served as {kind or 'no type'}, expected {' or '.join(wanted)}")
        results.append({"path": path, "url": url, "status": status, "content_type": kind, "same_bytes": same})
    document = {"schema": "qrscan-publisher-readback/1", "origin": origin,
                "engine": record["engine"], "checked_at": datetime.datetime.now(datetime.timezone.utc).isoformat(),
                "files": results, "problems": problems}
    if receipt:
        pathlib.Path(receipt).write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8")
    if problems:
        raise Refused("; ".join(problems))
    return len(results)


def self_test(archive, package):
    """Stage HEAD and check it, then refuse each kind of tree and page the site must not hold."""
    failures = []

    def refused(name, action, needle):
        try:
            action()
        except Refused as error:
            if needle not in str(error):
                failures.append(f"{name}: refused with {error!s}, expected {needle!r}")
        else:
            failures.append(f"{name}: accepted")

    commit = commit_of("HEAD", ROOT)
    source, config = source_of(commit, ROOT)
    skill = config["skill"]
    module = config["joomla"] = module_of(config, package, module_release(commit, ROOT))
    with tempfile.TemporaryDirectory() as temporary:
        box = pathlib.Path(temporary)
        revision = None
        try:
            revision, count = stage("HEAD", archive, package, box / "good")
            if verify(box / "good") != (revision, count):
                failures.append("a fresh stage does not verify as itself")
        except Refused as error:
            failures.append(f"the stage of HEAD was refused: {error}")
        if revision:
            good = box / "good"
            discovery = json.loads((good / ".well-known/agent-skills/index.json").read_text())
            entry = discovery["skills"][0]
            if discovery["$schema"] != DISCOVERY_SCHEMA or entry["type"] != "archive":
                failures.append("the discovery index is not a 0.2.0 archive entry")
            if entry["digest"] != f"sha256:{sha256(archive)}" or not (good / entry["url"].lstrip("/")).is_file():
                failures.append("the discovery entry does not name the staged archive by its digest")
            legacy = json.loads((good / ".well-known/skills/index.json").read_text())["skills"][0]
            if legacy["files"][0] != "SKILL.md" or any(
                    not (good / ".well-known/skills" / legacy["name"] / path).is_file() for path in legacy["files"]):
                failures.append("the older index names a file that is not staged")
            if (good / "LICENSE").read_bytes() != (ROOT / "LICENSE").read_bytes():
                failures.append("the staged LICENSE is not the engine's")
            if not (good / ".github/workflows/check.yml").is_file() or (good / "mirror").exists():
                failures.append("the workflow sources were not staged as .github/workflows/")
            films = [page for page in config["pages"] if "film" in page]
            if (good / "sitemap.xml").read_text().count("<video:video>") != len(films):
                failures.append("the sitemap does not describe each film once in each language")
            for page in pages_of(config):
                # A command that the reader sends to a service on their own machine is not an address to visit.
                text = ordinary(config, page, (good / page["path"]).read_text()).replace(" http://localhost:", " ")
                if "url" not in page:
                    if "<script" in text or '<meta name="robots" content="noindex">' not in text:
                        failures.append(f"{page['path']} holds a data block or could be indexed")
                    continue
                if text.count("<script") != 1 or f'<script type="{DATA}">' not in text or "http://" in text:
                    failures.append(f"{page['path']} holds more than its data block or a plain-http address")
                data = json.loads(re.search(rf'<script type="{re.escape(DATA)}">(.*?)</script>', text, re.S)[1])
                if {"Review", "Rating", "AggregateRating", "Offer"} & {node["@type"] for node in data["@graph"]}:
                    failures.append(f"{page['path']} claims a review, a rating or an offer")
            lost = (good / "404.html").read_text()
            if '<meta name="robots" content="noindex">' not in lost or 'rel="canonical"' in lost:
                failures.append("the page for an unknown address could be indexed")
            listed = re.findall(r"<loc>([^<]+)</loc>", (good / "sitemap.xml").read_text())
            if listed != [ORIGIN + page["url"] for page in config["pages"]] + demos(config) + config.get("beside", []):
                failures.append("the sitemap does not list the site's pages, the demo and the pages beside it")
            if (good / "sitemap.txt").read_text().splitlines() != listed:
                failures.append("the plain sitemap does not hold the addresses of the other one")
            robots = (good / "robots.txt").read_text().splitlines()
            if not {f"Sitemap: {ORIGIN}/sitemap.{form}" for form in ("xml", "txt")} <= set(robots):
                failures.append("robots.txt does not name both sitemaps")
            refused("a second stage into the same directory", lambda: stage("HEAD", archive, package, good), "is not empty")

            def copy(name):
                target = box / name
                for path in good.rglob("*"):
                    if path.is_file():
                        (target / path.relative_to(good)).parent.mkdir(parents=True, exist_ok=True)
                        (target / path.relative_to(good)).write_bytes(path.read_bytes())
                return target

            edited = copy("edited")
            (edited / "privacy/index.html").write_bytes((edited / "privacy/index.html").read_bytes() + b"<!-- edited -->\n")
            refused("a page edited by hand", lambda: verify(edited), "differs from the stage: privacy/index.html")
            added = copy("added")
            (added / "extra.txt").write_text("added by hand\n")
            refused("a file added by hand", lambda: verify(added), "not from the stage: extra.txt")
            removed = copy("removed")
            (removed / "LICENSE").unlink()
            refused("a missing file", lambda: verify(removed), "missing LICENSE")
            proof = config["search_console"]
            if (good / proof).read_bytes() != b"google-site-verification: " + proof.encode():
                failures.append("the proof file of Search Console does not hold its one line")
            unproved = copy("unproved")
            (unproved / proof).write_bytes((good / proof).read_bytes() + b"\n")
            refused("a changed proof file", lambda: verify(unproved), f"differs from the stage: {proof}")
            (unproved / proof).unlink()
            refused("a missing proof file", lambda: verify(unproved), f"missing {proof}")
            for name in (None, "proof.html", "google1c3adbfccfc79ecd.html/../x"):
                refused(f"{name!r} as a proof file", lambda: search_console({"search_console": name}), "as the proof file")
            if (good / f"{config['index_now']}.txt").read_text() != config["index_now"]:
                failures.append("the key file of IndexNow does not hold the key")
            for key in (None, "", "../x", config["index_now"] + "\n"):
                refused(f"{key!r} as the key of IndexNow", lambda: index_now({"index_now": key}), "as the key of IndexNow")
            swapped = copy("swapped")
            published = swapped / ".well-known/agent-skills" / archive_name(skill)
            published.write_bytes(published.read_bytes() + b"\0")
            refused("another skill archive", lambda: verify(swapped), "is not the published file")
            unarchived = copy("unarchived")
            (unarchived / ".well-known/agent-skills" / archive_name(skill)).unlink()
            refused("no skill archive", lambda: verify(unarchived), f"missing .well-known/agent-skills/{archive_name(skill)}")
            other = copy("other")
            record = json.loads((good / "SOURCE.json").read_text())
            changed = dict(record, engine=dict(record["engine"], repository="https://example.test/fork"))
            (other / "SOURCE.json").write_text(json.dumps(changed))
            refused("a record that names another repository", lambda: verify(other), "not a stage record")
            with_git = copy("with-git")
            (with_git / ".git").mkdir()
            (with_git / ".git" / "HEAD").write_text("ref: refs/heads/main\n")
            try:
                verify(with_git)
            except Refused as error:
                failures.append(f"a repository's own .git directory was counted: {error}")

            # The Joomla module: its package, its files and its pages come from one file and from nothing else.
            held = module_file(config, module.release)
            changed = copy("module")
            (changed / held).write_bytes(package + b"\0")
            refused("another Joomla package", lambda: verify(changed), "the module is not the published package")
            (changed / held).unlink()
            refused("no Joomla package", lambda: verify(changed), f"missing {held}")
            (changed / held).write_bytes(package)
            script = next(path for path in module.media() if path.endswith("/view.js"))
            (changed / script).write_bytes((good / script).read_bytes() + b"\n")
            refused("a file of the module changed by hand", lambda: verify(changed), f"differs from the stage: {script}")

            def with_layout(before, after):
                """Read the module once its layout has AFTER in place of BEFORE."""
                other = joomla_demo.Module(package)
                layout_of = other.files["tmpl/default.php"].decode()
                if before not in layout_of:
                    failures.append(f"the layout of the module lacks the expected {before}")
                other.files["tmpl/default.php"] = layout_of.replace(before, after, 1).encode()
                return other.markup

            refused("a layout with another expression", with_layout("$scanner['texts']['idle']", "$scanner['texts']['found']"),
                    "has an expression that this program does not know")
            refused("a layout with another statement", with_layout("$id       =", "$app->setHeader('X', '1'); $id       ="),
                    "has a statement that this program does not know")
            refused("a layout that writes the request", with_layout("</details>", "<?= $_GET['q'] ?></details>"), "is not one block")
            unnamed_language = json.loads(source["site.json"])
            del module_page(unnamed_language)["module"]["languages"]["fr-FR"]
            refused("a language of the module without a name", lambda: module_of(unnamed_language, package, module.release),
                    "site.json names the languages")

            # Each page rule, on the good tree with one page changed.
            files = {path.relative_to(good).as_posix(): path.read_bytes() for path in good.rglob("*") if path.is_file()}
            index = files["index.html"].decode()

            def with_index(text):
                return lambda: check_pages(dict(files, **{"index.html": text.encode()}), config, commit, ROOT)

            refused("a script", with_index(index.replace("</main>", "<script>1</script></main>")), "a <script> element")
            refused("a script with an address",
                    with_index(index.replace("</main>", f'<script type="{DATA}" src="/x.js"></script></main>')),
                    "a <script> element")
            refused("other structured data", with_index(index.replace('"programmingLanguage": "Rust"', '"programmingLanguage": "C"')),
                    "structured data differs")
            refused("a second data block",
                    with_index(index.replace("</main>", f'<script type="{DATA}">{{}}</script></main>')), "structured data differs")
            refused("a picture that is not a file of the site",
                    with_index(index.replace("</main>", '<img alt="x" src="/x.png" width="1" height="1"></main>')),
                    "is not a file of assets/")
            refused("a picture with another size", with_index(index.replace('width="720"', 'width="721"', 1)), "the page says otherwise")
            refused("a picture without a text alternative",
                    with_index(index.replace("</main>", f'<img alt="" src="{ICON}" width="96" height="96"></main>')),
                    "without alt text")
            refused("a page without the icon", with_index(index.replace(f'src="{ICON}"', 'src="/assets/other.png"', 1)),
                    "is not the site's icon")
            more = f'<a href="{PRODUCT_SITE}/">x</a>' * (MOST_PRODUCT_LINKS + 1)
            refused("too many links to the product's site", with_index(index.replace("</main>", more + "</main>")),
                    f"links to {PRODUCT_SITE}")
            refused("a page that still names another skill version",
                    with_index(index.replace(f"skill {skill['version']}", "skill 0.0.0")), "does not name the skill")

            def with_page(path, before, after):
                changed = files[path].decode()
                if before not in changed:
                    failures.append(f"{path} lacks the expected {before}")
                return lambda: check_pages(dict(files, **{path: changed.replace(before, after).encode()}), config, commit, ROOT)

            for page in (module_pages(config)[tag] for tag in (joomla_demo.ENGLISH, "ar-AA")):
                path, parts = page["path"], module_parts(config, page)
                for name, part in parts.items():
                    refused(f"{path} without the {name} of the module", with_page(path, part, ""), f"does not hold the {name}")
                    refused(f"{path} with the {name} of the module twice", with_page(path, part, part * 2), f"does not hold the {name}")
                refused(f"{path} with a script besides the module's", with_page(path, "</main>", '<script src="/x.js"></script></main>'),
                        "a <script> element")
                refused(f"{path} that promises no script", with_page(
                    path, html.escape(promise_of(config, page), quote=False), config["languages"][ENGLISH]["words"]["promise"]), "does not say truly")
            refused("the module on another page", with_index(index.replace("</main>", f"{module.markup()}</main>")), "a <input> element")
            refused("an indexed page for unknown addresses", with_page("404.html", 'content="noindex"', 'content="index"'),
                    "metadata differs")
            refused("a title that is not the one of site.json", with_page("terms/index.html", "<title>", "<title>x "),
                    "the title or the description differs")
            short = [dict(page, title="Privacy") if page["url"] == "/privacy/" else page for page in config["pages"]]
            refused("a short title", lambda: check_pages(
                dict(files, **{"privacy/index.html": layout(dict(config, pages=short), short[[p["url"] for p in short].index("/privacy/")],
                                                             source["pages/privacy.html"].decode()).encode()}),
                dict(config, pages=short), commit, ROOT), "a title of")
            refused("a picture that no page shows", lambda: check_pages(
                files, dict(config, pictures=dict(config["pictures"], **{"assets/unused.webp": {"from": "README.md"}})), commit, ROOT),
                "no page shows assets/unused.webp")
            card = config["pictures"][CARD[1:]]
            refused("a picture older than its source", lambda: originals({CARD[1:]: dict(card, made="0" * 64)}, commit, ROOT),
                    "is older than")
            def with_pictures(pictures):
                language = dict(config["languages"][ENGLISH], pictures=pictures)
                return lambda: pictures_of_languages(dict(config, languages={ENGLISH: language}), source, commit, ROOT)

            stall = {"src": "/assets/market.webp", "alt": "A market table with five codes."}
            refused("a picture of a language that no page shows", with_pictures({"market": stall}),
                    "holds a picture market in en, which no page in en shows")
            shown = "pages/index.html"
            before, source[shown] = source[shown], source[shown] + b"<img {{market}}> {{market.aztec}} {{market.original}}"
            refused("a picture of a language that is no picture of the site",
                    with_pictures({"market": dict(stall, src="/assets/none.webp")}), "is not one of `pictures`")
            facts = with_pictures({"market": stall})()
            sample = language_pictures(source[shown].decode(), {"pictures": {"market": stall}}, facts)
            if not sample.endswith(f'<img src="/assets/market.webp" width="1080" height="720" alt="{stall["alt"]}"> '
                                   f"PAID 14.50 {RAW}/main/{SCENES}/market.jpg"):
                failures.append(f"a picture that site.json holds for a language became {sample[-200:]}")
            source[shown] = before
            refused("a picture from a file that is not here", lambda: originals({"assets/x.webp": {"from": "no/such.png"}}, commit, ROOT),
                    "which is not in this repository")
            refused("a file that is not a picture", lambda: picture_size("assets/x.webp", b"RIFF"), "not a readable WEBP")
            refused("an event handler", with_index(index.replace("<main ", '<main onclick="x()" ')), "a onclick attribute")
            refused("a second stylesheet",
                    with_index(index.replace("</head>", '<link rel="stylesheet" href="https://example.com/a.css"></head>')),
                    "instead of the one /assets/site.css")
            refused("an address read nowhere in the engine",
                    with_index(index.replace("</main>", '<a href="https://example.com/not-in-the-engine">x</a></main>')),
                    "appears in no file of this repository")
            refused("a repository file that does not exist",
                    with_index(index.replace("</main>", f'<a href="{REPOSITORY}/blob/main/no/such/file.md">x</a></main>')),
                    "names a path that is not in this repository")
            refused("a photo to download that does not exist",
                    with_index(index.replace("</main>", f'<a href="{RAW}/main/no/such/photo.jpg">x</a></main>')),
                    "names a path that is not in this repository")
            refused("a link to no page", with_index(index.replace("</main>", '<a href="/nowhere/">x</a></main>')),
                    "names no file of the site")
            refused("an anchor to no id", with_index(index.replace("</main>", '<a href="/privacy/#nowhere">x</a></main>')),
                    "names no id of privacy/index.html")
            refused("a plain-http address", with_index(index.replace("</main>", '<a href="http://example.com/">x</a></main>')),
                    "neither a path of this site nor an https address")
            refused("no color-scheme", with_index(index.replace('<meta name="color-scheme" content="light dark">', "")),
                    "no color-scheme declaration")
            # The films. Each refusal reads the whole site: the first one in English, one from right to left, the last one.
            for page in (films[0], next(page for page in films if language_of(page) == "ar"), films[-1]):
                shown, lang = files[page["path"]].decode(), language_of(page)
                promise, player_says = config["languages"][lang]["words"]["promise"], config["film_words"][lang]["footer"]
                frame = re.search(r"<iframe [^>]*></iframe>", shown)[0]
                for name, wrong in {"a film page without its player": "", "a film page with two players": frame * 2,
                                    "a player that sets cookies": frame.replace("youtube-nocookie.com", "youtube.com"),
                                    "the player of another film": frame.replace(config["films"][page["film"]]["id"], "A" * 11),
                                    "a player that starts by itself": frame.replace("?hl=", "?autoplay=1&amp;hl=")}.items():
                    refused(f"{name} in {lang}", with_page(page["path"], frame, wrong), "not the one player of a film page")
                last = config["films"][page["film"]]["times"][-1]
                refused(f"a line after the end in {lang}", with_page(page["path"], f"start={last}&amp;", "start=99&amp;"),
                        "appears in no file of this repository")
                refused(f"a film page in {lang} that promises no script", with_page(page["path"], player_says, promise), "does not say truly")
                refused(f"a film page in {lang} that says nothing of its player", with_page(page["path"], player_says, "x"), "does not say truly")
                refused(f"a film page in {lang} with its own thumbnail", with_page(
                    page["path"], "</main>", f'<img src="{thumbnail(page["film"])}" width="1" height="1" alt="x"></main>'),
                    "a picture besides the player")
            for lang, language in config["languages"].items():
                front, spoken = files[f"{home_of(config, lang)[1:]}index.html"].decode(), films_language(config, lang)
                foreign = f' hreflang="{spoken}"' if spoken != lang else ""
                every = film_address(config, "films", spoken)
                if f'<a href="{html.escape(every)}"{foreign}>' not in front:
                    failures.append(f"the home page in {lang} does not lead to the films in {spoken}")
                listed = files[urllib.parse.unquote(every[1:]) + "index.html"].decode()
                for page in films:
                    if language_of(page) == spoken and f'<a href="{html.escape(page["url"])}">{html.escape(page["title"])}</a>' not in listed:
                        failures.append(f"the list of films in {spoken} does not name {page['url']}")
            for page in films:
                for word, entry in config["films"][page["film"]]["links"].items():
                    link = f"<a {attributes_of(store_of(entry, language_of(page)), language_of(page))}>{html.escape(word, quote=False)}</a>"
                    if link not in files[page["path"]].decode():
                        failures.append(f"the first step of {page['url']} does not open the store of {word}")
                shown, given = files[page["path"]].decode(), config["films"][page["film"]]["texts"][language_of(page)]["result"]
                if re.search(r">[^<]*https://", shown[shown.index("<main"):shown.index("</main>")]):
                    failures.append(f"{page['url']} shows an address that is no link")
                if config["languages"][language_of(page)].get("dir") == "rtl":
                    told = re.sub(r'<bdi dir="ltr">.*?</bdi>', "\n", shown[shown.index("<main"):shown.index("</main>")])
                    if re.search(r"[\w-]:? <a\b|</a> [\w-]", told, re.ASCII):
                        failures.append(f"{page['url']} shows the words of a command in the wrong order")
                    if re.search(r"(?<![!-~])@[\w.-]+/|[)}?];", html.unescape(re.sub(r"<[^>]+>", "\n", told))):
                        failures.append(f"{page['url']} shows the first or the last sign of a line of code on its other side")
                for url in re.findall(r"https://\S+", given):
                    if f'<li><a href="{html.escape(url)}"' not in shown:
                        failures.append(f"{page['url']} has no link to {url}")
            for sample in ("ثبّت ⟦@a-b/c⟧.", "ثبّتها: npm install @a-b/c (مجانية)", "اقرأ: ⟦let x = scan(photo)?;⟧", "بلغة ⟦C#⟧، (QR)",
                           "הפעילו ⟦.NET 8⟧.", "ב־Rust 1.95; ב־Node.js", "צפו [ב־YouTube].", 'אומרים "see sharp": "לראות חד".'):
                text, wanted = re.sub("[⟦⟧]", "", sample), sample.replace("⟦", '<bdi dir="ltr">').replace("⟧", "</bdi>")
                if said(config, "ar", text) != wanted or said(config, "en", text) != text:
                    failures.append(f"another text from right to left: {said(config, 'ar', text)}")
            film = next(iter(config["films"]))
            texts = json.loads(source[f"{FILMS}/{film}.json"])

            def with_film(needle, name, block=None, lost=(), **changes):
                """Refuse the FILM when its texts in French, or its BLOCK of site.json, change like this, or without the LOST languages."""
                fresh = json.loads(source["site.json"])
                fresh["films"][film].update(block or {})
                changed = {lang: dict(text, **(changes if lang == "fr" else {})) for lang, text in texts.items() if lang not in lost}
                files_of = dict(source, **{f"{FILMS}/{film}.json": json.dumps(changed).encode()})
                refused(name, lambda: (add_films(fresh, files_of), check_routes(fresh)), needle)

            with_film("lines in fr for", "a film with a line less than its times", lines=texts["fr"]["lines"][:-1])
            with_film("has other parts: subtitle", "a film with a text nobody shows", subtitle="x")
            with_film("does not name", "a first step without the name of the store", steps=["x", *texts["fr"]["steps"][1:]])
            with_film(f"the group film-{film} has no page in fr", "a film that misses a language", lost=("fr",))
            with_film("do not follow each other", "a line after the end of the film", block={"times": [0, 9999]})
            with_film("which site.json still waits for", "a language that waits for a film it has", block={"not_translated": [*config["films"][film]["not_translated"], "fr"]})
            with_film("does not match the output path", "a film with an address in capitals", slug="Film")
            refused("a player on another page", with_index(index.replace("</main>", f"{frame}</main>")), "not the one player of a film page")
            for page in config["pages"]:
                lang = language_of(page)
                if page.get("group") != "support":
                    continue
                shown, promise = files[page["path"]].decode(), html.escape(config["languages"][lang]["words"]["promise"], quote=False)
                player_says = config["film_words"].get(lang, {}).get("footer", "x")
                for name, wrong in {"nothing": shown.replace(promise, "x"), "that it shows a player": shown.replace(promise, player_says)}.items():
                    if check_footer(parse(shown), page, config) or not check_footer(parse(wrong), page, config):
                        failures.append(f"a footer in {lang} that says {name}: accepted")
                broken = dict(config["languages"], **{lang: dict(config["languages"][lang], words=dict(config["languages"][lang]["words"], footer=["x"]))})
                refused(f"a footer in {lang} without the promise", lambda: check_routes(dict(config, languages=broken)), f"the footer in {lang} does not say")
            for guide in (page for page in config["pages"] if "poster" in page and "film" not in page):
                path, poster = guide["path"], guide["poster"]
                document = files[path].decode()

                def changed_guide(before, after):
                    if before not in document:
                        raise Refused(f"{path} lacks the expected {before}")
                    changed = dict(files, **{path: document.replace(before, after, 1).encode()})
                    check_pages(changed, config, commit, ROOT)

                refused("another image origin", lambda: changed_guide(f'src="{poster}"', 'src="https://example.test/photo.jpg"'),
                        "does not name this guide's local poster")
                described = document.index("<main")  # the first picture after it is the poster, not the site's icon
                refused("missing image description",
                        lambda: check_pages(dict(files, **{path: (document[:described] + document[described:].replace(
                            " alt=", " data-removed-alt=", 1)).encode()}), config, commit, ROOT),
                        "without alt text")
                refused("another canonical URL", lambda: changed_guide(f'rel="canonical" href="{ORIGIN}',
                                                                       'rel="canonical" href="https://example.test'),
                        "metadata differs")
                refused("another social preview", lambda: changed_guide(f'property="og:image" content="{ORIGIN}{poster}"',
                                                                       'property="og:image" content="/wrong.jpg"'),
                        "metadata differs")
                refused("untranslated alternate", lambda: changed_guide('hreflang="fr"', 'hreflang="en"'),
                        "names two pages for one language")
            # Every language but English: the same mistakes, on its own help page and its own words.
            helps = {language_of(page): page for page in config["pages"] if page.get("group") == "support"}
            others = [lang for lang in config["languages"] if lang != ENGLISH]
            for place, lang in enumerate(others):
                own, neighbour = helps[lang]["path"], others[place - 1]
                heads = {language: f'<link rel="alternate" hreflang="{language}" href="{html.escape(ORIGIN + page["url"])}">'
                         for language, page in helps.items()}
                for group in IN_EVERY_LANGUAGE:
                    without = [page for page in config["pages"] if (page.get("group"), language_of(page)) != (group, lang)]
                    refused(f"no {group} page in {lang}", lambda: check_routes(dict(config, pages=without)),
                            f"the group {group} has no page in {lang}")
                refused(f"a page in {lang} that does not name a translation",
                        with_page(own, heads[neighbour], ""), f"names no translation for {neighbour}")
                install = next(page for page in config["pages"]
                               if page.get("group") == "install" and language_of(page) == lang)
                refused(f"a page that names one in {lang}, which does not name it back",
                        with_page("support/index.html", heads[lang],
                                  f'<link rel="alternate" hreflang="{lang}" href="{html.escape(ORIGIN + install["url"])}">'),
                        "which does not name it back")
                region = config["languages"][neighbour]["regions"][0]
                refused(f"a link in {lang} to the product's pages in {neighbour}",
                        with_page(own, "</main>", f'<a href="{PRODUCT_SITE}/{region}">x</a></main>'), "does not open the pages of")
                refused(f"a sentence in English in {lang}",
                        with_page(own, "</main>", "<p>Keep the code sharp and large, with its quiet zone.</p></main>"),
                        "left in English: 'Keep the code")
                written = config["languages"][lang].get("dir")
                refused(f"another writing direction in {lang}",
                        with_page(own, f'<html lang="{lang}"' + (f' dir="{written}"' if written else ""),
                                  f'<html lang="{lang}"' + ("" if written else ' dir="rtl"')), "wrong writing direction")
            still = config.get("not_translated", {})
            for group, waiting, needle in (
                    ("support", [others[0]], "cannot let the group support wait"),
                    ("no-such-group", [others[0]], "cannot let the group no-such-group wait"),
                    ("canva", [ENGLISH], "cannot let the group canva wait"),
                    ("canva", ["fr"], "has a page in fr, which site.json still waits for")):
                refused(f"{waiting[0]} waiting for {group}",
                        lambda: check_routes(dict(config, not_translated={group: [*still.get(group, []), *waiting]})), needle)
            borrowed = [dict(page, poster="/assets/canva-guide-de.jpg") if (page.get("group"), language_of(page)) == ("canva", others[-1])
                        else page for page in config["pages"]]
            refused(f"a guide in {others[-1]} with the photograph of another language",
                    lambda: check_routes(dict(config, pages=borrowed)), "or the one that languages share")
            refused("a guide that is missing and that site.json does not wait for", lambda: check_routes(
                dict(config, pages=[page for page in config["pages"] if (page.get("group"), language_of(page)) != ("canva", "fr")])),
                "the group canva has no page in fr")
            for text, width in (("สแกนคิวอาร์โค้ด", 12), ("掃描 QR", 7), ("قارئ", 4), ("đọc mã", 6)):
                if columns(text) != width:
                    failures.append(f"{text} counts for {columns(text)} columns instead of {width}")
            # The rules of a site in several languages, on its French help page.
            translated = next(page for page in config["pages"] if page.get("group") == "support" and language_of(page) == "fr")
            help_page, last = translated["path"], list(config["languages"])[-1]
            alternates = translations(config, translated)

            def alternate(language, url):
                return f'<link rel="alternate" hreflang="{language}" href="{html.escape(ORIGIN + url)}">'

            def with_help(more):
                return with_page(help_page, "</main>", f"{more}</main>")

            docs = {"url": "https://docs.example/fr/", "lang": "fr", "name": "Read the Docs"}
            moved = named_links("<a {{python_docs}}>{{python_docs.name}}</a>", {"python_docs": docs}, "fr")
            if moved != '<a href="https://docs.example/fr/">Read the Docs</a>':
                failures.append(f"a link that site.json moves to the page's language became {moved}")
            refused("a link that site.json does not hold for the language",
                    lambda: layout(config, translated, "<main id=\"main\"><a {{python_docs.words}}>x</a></main>"),
                    "that the stage program does not know")
            alone = [page for page in config["pages"] if (page.get("group"), language_of(page)) != ("support", last)]
            refused("a page that is not translated into one language", lambda: check_routes(dict(config, pages=alone)),
                    f"has no page in {last}")
            refused("a page that does not name one of its translations",
                    with_page(help_page, alternate(last, alternates[last]), ""), f"names no translation for {last}")
            refused("a translation that is not named back",
                    with_page("support/index.html", alternate("fr", translated["url"]),
                              alternate("fr", next(page["url"] for page in config["pages"]
                                                   if page.get("group") == "install" and language_of(page) == "fr"))),
                    "which does not name it back")
            refused("a translation in another language",
                    with_page(help_page, alternate(last, alternates[last]), alternate(last, alternates[ENGLISH])),
                    f"as its page in {last}, which is in {ENGLISH}")
            refused("a page of the product's site in another language",
                    with_help(f'<a href="{PRODUCT_SITE}/en-US/qr-code-scanner">x</a>'), "does not open the pages of")
            refused("a sentence left in English", with_help("<p>Keep the code sharp and large in the picture.</p>"),
                    "left in English")
            refused("a long text marked as English",
                    with_help('<p lang="en">Keep the quiet zone clear around every code that you print.</p>'), "left in English")
            refused("a description left in English",
                    with_help(f'<img src="{ICON}" width="96" height="96" alt="The icon of the scanner and its frame">'), "left in English")
            refused("a menu of languages without one of them",
                    with_page(help_page, f'<li><a href="{html.escape(alternates[last])}" hreflang="{last}" lang="{last}">'
                                         f'{html.escape(config["languages"][last]["name"])}</a></li>\n', ""),
                    "the menu of languages differs")
            refused("a page that names another language", with_page(help_page, '<html lang="fr">', '<html lang="en">'),
                    "which is in en")
            refused("a notice in English that site.json does not keep", lambda: check_pages(
                files, dict(config, kept_in_english={}), commit, ROOT), "left in English")
            refused("a sentence kept in English that no page shows", lambda: check_pages(
                files, dict(config, kept_in_english=dict(config["kept_in_english"], **{"Shown nowhere.": "x"})), commit, ROOT),
                "no page shows 'Shown nowhere.'")
            folder = "zapier"
            link = f'href="{REPOSITORY}/tree/main/integrations/{folder}"'

            def with_config(**changes):
                return lambda: check_pages(files, dict(config, **changes), commit, ROOT)

            unnamed = {name: anchor for name, anchor in config["integrations"].items() if name != folder}
            refused("an integration folder site.json does not name", with_config(integrations=unnamed),
                    f"integrations/{folder} is neither an integration")
            refused("a folder site.json names that does not exist",
                    with_config(integration_parts=dict(config["integration_parts"], **{"no-such-folder": "x"})),
                    "integrations/no-such-folder, which is not in this repository")
            refused("an integration the index does not link",
                    with_index(index.replace(link, f'href="{REPOSITORY}/tree/main/integrations"')),
                    f"index.html does not link integrations/{folder}")
            refused("an integration with no privacy note",
                    with_config(integrations=dict(config["integrations"], **{folder: "nowhere"})),
                    f"privacy/index.html has no note nowhere for integrations/{folder}")
            refused("a stylesheet that loads a font", lambda: check_css("@font-face { font-family: x; }"), "@font-face")
            refused("a stylesheet that imports", lambda: check_css('@import "https://example.com/a.css";'), "@import")

            # The skill archive: one changed file, with a pin that matches it, still differs from
            # the skill's source at the release commit.
            buffer = io.BytesIO()
            members, _ = skill_files(archive, skill, ROOT)
            with tarfile.open(fileobj=buffer, mode="w:gz") as bundle:
                for path, data in sorted(members.items()):
                    if path == "SKILL.md":
                        data += b"\nChanged after the release.\n"
                    info = tarfile.TarInfo(path)
                    info.size = len(data)
                    bundle.addfile(info, io.BytesIO(data))
            forged = buffer.getvalue()
            refused("an archive whose files differ from the release commit",
                    lambda: skill_files(forged, dict(skill, sha256=sha256(forged)), ROOT), "differs from")
            buffer = io.BytesIO()
            with tarfile.open(fileobj=buffer, mode="w:gz") as bundle:
                info = tarfile.TarInfo("SKILL.md")
                info.type, info.linkname = tarfile.SYMTYPE, "/etc/passwd"
                bundle.addfile(info)
            linked = buffer.getvalue()
            refused("an archive with a link", lambda: skill_files(linked, dict(skill, sha256=sha256(linked)), ROOT),
                    "a link or a special file")
        refused("a revision that does not exist",
                lambda: stage("0000000000000000000000000000000000000000", archive, package, box / "none"), "is not a commit")
    for failure in failures:
        print(f"SELF-TEST FAILED · {failure}", file=sys.stderr)
    print(f"self-test: {'FAILED' if failures else 'ok'} (stage, verification, page and configuration checks, "
          "skill archive and revision checks)")
    return 1 if failures else 0


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--archive", help="the published skill archive that site.json pins")
    parser.add_argument("--module", help=f"the published Joomla package that {joomla_demo.UPDATES} names")
    commands = parser.add_subparsers(dest="command")
    one = commands.add_parser("stage", help="write the site's tree from one commit")
    one.add_argument("--revision", default="HEAD")
    one.add_argument("--archive", dest="stage_archive", required=True)
    one.add_argument("--module", dest="stage_module", required=True)
    one.add_argument("--out", required=True)
    two = commands.add_parser("verify", help="check that a tree is exactly the stage of the commit it names")
    two.add_argument("directory")
    three = commands.add_parser("readback", help="check that a published origin serves the tree")
    three.add_argument("directory")
    three.add_argument("origin")
    three.add_argument("--receipt")
    args = parser.parse_args()
    try:
        if args.self_test:
            if not args.archive or not args.module:
                parser.error("--self-test needs --archive and --module")
            return self_test(pathlib.Path(args.archive).read_bytes(), pathlib.Path(args.module).read_bytes())
        if args.command == "stage":
            revision, count = stage(args.revision, pathlib.Path(args.stage_archive).read_bytes(), pathlib.Path(args.stage_module).read_bytes(), args.out)
            print(f"staged {count} files from {revision} into {args.out}")
        elif args.command == "verify":
            revision, count = verify(args.directory)
            print(f"ok    {count} files equal the stage of {revision}")
        elif args.command == "readback":
            count = readback(args.directory, args.origin, args.receipt)
            print(f"ok    {args.origin} serves the {count} published files of this tree")
        else:
            parser.print_usage(sys.stderr)
            return 2
    except Refused as error:
        print(f"{NAME}: {error}", file=sys.stderr)
        return 1
    except OSError as error:
        print(f"{NAME}: {error}", file=sys.stderr)
        return 1
    except subprocess.CalledProcessError as error:
        print(f"{NAME}: git failed: {error.stderr.decode(errors='replace').strip()}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
