#!/usr/bin/env python3
"""Check that the public texts of the scanner link the QR Code AI website well.

Four rules, on the files git tracks:

  language  A link leads to a page in the language of the text. An English text links /en-US/, a
            French one /fr-FR/, and so on. A page that exists in English only may be linked from any
            text. The language comes from the file: README_ja_JP.md, texts/ja.json, the folder of a
            language file, the keys of a translations JSON, the `lang` of an HTML page, the region of
            regions-data.js.
  address   A link is a page of scripts/site-pages.json, with its language: https://qrcode-ai.com
            alone, or without /en-US, redirects. Code samples and the text of a QR code are not
            links: in Markdown and HTML, neither what is written as code nor the description of a
            picture is read. A publication sheet (SHEETS) is the exception: the text to paste in a
            form is one of its blocks.
  complete  A page that a visitor of a store, a registry or a site reads links nine pages: the home
            page, the two scanners, the two phone app pages, the two generators, and one guide for
            QR codes and one for barcodes. SHORTER names each page that holds fewer, with the
            links it leaves out and why. A translation into a language that the site does not have
            is not asked for them.
  demo      A hosted demo opens at a tag, demos-v0.16.0. A page opens the one that README.md opens:
            a translation left on the tag before shows a scanner that its text no longer describes.

Every Markdown, MDX, HTML, notebook and NuGet page is a public page, unless NOT_A_PAGE says what it
is: a new page is therefore checked from its first commit.

scripts/site-pages.json holds the nine addresses of each of the 48 languages, and the other pages of
the sitemap, read on the day it names. To link a page the site added since, add its address there
after opening it.

    check-site-links.py            check, and report what the files of REPORT_ONLY need
    check-site-links.py --strict   the files of REPORT_ONLY fail the check too

Exit 0 when every rule holds, 1 when one does not. Stdlib only, no network.
"""
import argparse
import collections
import fnmatch
import html
import json
import pathlib
import re
import subprocess
import tomllib
from urllib.parse import unquote

ROOT = pathlib.Path(__file__).resolve().parents[1]
SITE = "https://qrcode-ai.com"
ENGLISH = "en-US"
NINE = {
    "home": "the home page", "qr_scanner": "the QR code scanner", "bc_scanner": "the barcode scanner",
    "qr_app": "the QR code scanner app", "bc_app": "the barcode scanner app",
    "qr_create": "the QR code generator", "bc_create": "the barcode generator",
    "qr_guides": "a QR code guide", "bc_guides": "a barcode guide",
}
SCANNERS = {"qr_scanner", "bc_scanner"}
APPS = {"qr_app", "bc_app"}
CREATION = {"qr_create", "bc_create"}
GUIDES = {"qr_guides", "bc_guides"}
HOME = {"home"}
ALL = set(NINE)

# Another task works on these files: what they need is printed, and does not fail the check.
REPORT_ONLY = ()

# ------------------------------------------------------------------------- what is a public page

PAGE_NAMES = ("*.md", "*.mdx", "*.html", "*.ipynb", "*.nuspec")
# Public pages in a file of another kind.
OTHER_PAGES = (
    "distribution/mcpb/manifest.json",           # its long_description, in Markdown
    "distribution/snap/snapcraft.yaml",          # its description
    "integrations/photoshop-uxp/listings.json",  # the Adobe Marketplace text, in each language
    "integrations/browser-extension/listing/chromium-translations.json",
    "integrations/browser-extension/listing/firefox-translations.json",
    "integrations/wordpress/plugin/readme.txt",
    "examples/web-vite/texts/*.json",            # the browser demo, one file for each language
    "examples/streamlit/texts/*.json",           # the page of the online demo, in each language
)
# distribution/releases/pins.toml freezes the folder of each container image. The newest one still
# holds the page of the public image, and is checked.
IMAGE_PAGE = re.compile(r"distribution/docker/v([\d.]+)/README\.md")
NOT_A_PAGE = {
    "a dated record": (
        "**/CHANGELOG.md", "distribution/submissions/**", "plans/**", "spec/corpus-truth-amendments.md"),
    "a licence text": (
        "LICENSING.md", "**/LICENSE-NOTES.md", "**/THIRD-PARTY.md", "**/ENGINE-THIRD-PARTY.md",
        "distribution/docker/SOURCE.md"),
    "for contributors and maintainers": (
        ".github/**", "AGENTS.md", "CODE_OF_CONDUCT.md", "CONTRIBUTING.md", "RELEASING.md", "SECURITY.md",
        "**/PUBLISHING.md", "**/MAINTAINING.md", "integrations/vscode/distribution/lane.md",
        "integrations/browser-extension/SOURCE.md", "docs/ask-ai-providers.md", "docs/assets/brand/ABOUT.md",
        "docs/assets/readme/heroes/ABOUT.md",
        "docs/assets/samples/ABOUT.md",
        "integrations/photoshop-uxp/media/icons/ARTWORK.md", "integrations/dify/template/TEMPLATE.md",
        "fixtures/**/*-FIXTURES.md"),
    "the specification, whose text is normative": ("spec/0*.md", "docs/ARCHITECTURE.md", "docs/SCORING.md"),
    "instructions that an assistant reads": (
        "integrations/agent-plugin/com.github.copilot/**", "integrations/agent-plugin/rules/**",
        "integrations/agent-plugin/dev.kiro/**", "skills/qrcode-barcode-scanner/references/**",
        "distribution/tessl/evals/**"),
    "a privacy statement": ("**/PRIVACY.md",),
    "a page of code: a test, a sample to copy, or the panel of an add-on": (
        "crates/qrcode-ai-scanner-wasm/examples/*.html", "crates/qrcode-ai-scanner-wasm/replay/**",
        "distribution/acceptance/drivers/**", "tests/wasm-browser/**", "playground/index.html",
        "integrations/adobe-express/src/**", "integrations/photoshop-uxp/src/**",
        "integrations/browser-extension/src/**", "docs/python-site/_templates/**"),
    "written by a script from pages that are checked": ("examples/codepen/prefill.html",),
    "a page without its words, which are checked in one file for each language": ("examples/web-vite/index.html",),
    "copied from another project": ("bindings/flutter/cargokit/**",),
    "the words of a notebook, whose addresses a script writes in the notebook": ("examples/notebooks/texts/*.md",),
    # An owner's sheet: the fields of a form and the steps to publish. The text a visitor reads is
    # another file, a README or a PAGE.md, which is checked.
    "a publication sheet, whose public text is another file": (
        "bindings/kotlin/LISTING.md", "bindings/ruby/LISTING.md", "bindings/swift/LISTING.md",
        "distribution/ecr-public/LISTING.md", "distribution/freebsd/LISTING.md", "distribution/jsr/LISTING.md",
        "distribution/quay/LISTING.md", "distribution/render/LISTING.md", "distribution/snap/LISTING.md",
        "distribution/wasmer/LISTING.md", "docs/python-site/LISTING.md", "examples/codepen/LISTING.md",
        "examples/kaggle/LISTING.md", "examples/notebooks/LISTING.md", "examples/streamlit/LISTING.md",
        "examples/web-vite/LISTING.md", "integrations/apify/LISTING.md", "integrations/jupyterlab/LISTING.md",
        "integrations/make/LISTING.md", "integrations/n8n/template/LISTING.md", "integrations/napari/LISTING.md",
        "integrations/raycast/LISTING.md", "integrations/replicate/LISTING.md",
        "integrations/wordpress/LISTING.md", "integrations/browser-extension/listing/chrome-web-store.md",
        "integrations/browser-extension/listing/edge-add-ons.md",
        "integrations/browser-extension/listing/firefox-add-ons.md",
        "integrations/browser-extension/listing/safari.md"),
}
# Sheets whose blocks and code hold the text that a store, a registry or a release shows.
SHEETS = ("**/LISTING.md", "distribution/releases/notes-template.md", "integrations/browser-extension/listing/*.md")
# Public pages that leave some of the nine out: which ones, and why.
SHORTER = {
    "integrations/adobe-express/LISTING.md": (
        GUIDES | HOME, "the description of the add-on holds 1,000 characters"),
    "integrations/canva/LISTING.md": (
        ALL - HOME, "a Canva listing takes one website address, and no link in its description"),
    "integrations/zapier/LISTING.md": (
        ALL - GUIDES - HOME, "Zapier refuses a link in the description of an integration"),
    "integrations/agent-plugin/claude-directory/skills/qrcode-barcode-scanner/SKILL.md": (
        ALL - SCANNERS, "the directory takes no promotion in the instructions of a plugin"),
    "integrations/comfyui/web/docs/QRCodeAIScanCodes/fa.md": (ALL - HOME, "QR Code AI has no page in Persian"),
    "distribution/publisher/pages/privacy.html": (ALL - HOME, "a privacy statement"),
    "distribution/publisher/pages/terms.html": (ALL - HOME, "the licences of the software"),
}
# A link that the program writing the site adds around each page of a folder.
AROUND = {"distribution/publisher/pages/*": HOME}

# --------------------------------------------------------------- the language of a text, by file

# A file that speaks several languages: a link may lead to a page in any of them, and each language
# has its nine links.
SEVERAL = {
    "integrations/canva/examples/packing-label/GALLERY.md": ("en-US", "fr-FR"),
    "integrations/dify/template/LISTING.md": ("en-US", "ja-JP", "zh-CN"),
    "docs/python-site/LISTING.md": ("en-US", "fr-FR", "de-DE", "es-ES", "pt-BR", "it-IT", "ja-JP"),
}
# The object of each language, or of each region, holds the links of that language.
BY_REGION = ("integrations/adobe-express/src/regions-data.js", "integrations/browser-extension/src/resources.js")
# A folder where the name of each file is its language.
BY_NAME = ("integrations/agent-plugin/kimi/locales/*.json", "examples/web-vite/texts/*.json",
           "examples/streamlit/texts/*.json", "integrations/joomla/listing/*.md",
           "integrations/comfyui/web/docs/QRCodeAIScanCodes/*.md")
# A folder where each language has its own folder.
BY_FOLDER = ("integrations/joomla/extension/**/language/*/*.ini", "integrations/node-red/nodes/locales/*/*.html",
             "docs/python-site/*/*.md")
# A JSON file where each key is a language: its object holds the links of that language.
BY_KEY = ("distribution/publisher/film-words.json", "distribution/publisher/films/*.json")
# Codes that name a language the site has under another code.
SAME = {"pt-br": "pt-BR", "zh-Hans": "zh-CN", "zh-Hant": "zh-TW", "nb": "no-NO", "nb-NO": "no-NO", "nn-NO": "no-NO"}

# ------------------------------------------------------------------ which files hold public links

LINKING = PAGE_NAMES + ("*.txt", "*.xml", "*.json", "*.yaml", "*.yml", "*.toml", "*.cff", "*.spec", "*.gemspec",
                        "*.csproj", "*.SRCINFO", "*PKGBUILD", "*APKBUILD", "*Portfile", "*/control", "*.nix",
                        "*Dockerfile", "*.ini")
# No visitor reads these files: tests, samples of images with their expected texts, and tools.
NO_LINK = ("fixtures/**", "tests/**", "**/test/**", "**/tests/**", "corpus.toml", "**/evidence/**", ".github/**",
           "scripts/**", "docs/assets/readme/**", "docs/assets/scenes/*.json",
           "docs/assets/scan-problems/*.json", "docs/assets/scan-from-photo/*.json", "distribution/releases/*.json",
           "distribution/submissions/**", "distribution/artifacthub/published-index-*.json",
           "**/package-lock.json", "**/CHANGELOG.md",
           # The texts that the pictures of a Tessl scenario hold.
           "distribution/tessl/evals/*/criteria.json",
           # Written by a script from pages that are checked.
           "examples/codepen/prefill.html",
           # What the photos of the browser demo hold, written by examples/build-demos.py from docs/assets/scenes.
           # scripts/check-demo-page.py --languages checks that each one opens the site in its language.
           "examples/web-vite/pictures.json",
           # The recipe of the first image, kept as its record.
           "distribution/docker/Dockerfile",
           # The record of the published Joomla package. Its address of the publisher takes its language
           # with the next version, whose file is updates-next.xml.
           "integrations/joomla/updates.xml")
# Addresses of the site that are not pages.
NOT_PAGES = {
    f"{SITE}/apple-touch-icon.png": "the picture of the server in the MCP registry",
}
# The texts of the QR codes in docs/assets/scenes, and the files that give one as an expected result.
SAMPLES = {SITE, f"{SITE}/qr-code-scanner", f"{SITE}/barcode-scanner", f"{SITE}/qr-code-generator"}
SHOW_SAMPLES = (
    "distribution/artifacthub/LISTING.md", "distribution/digitalocean/LISTING.md", "distribution/obs/LISTING.md",
    "distribution/railway/LISTING.md", "distribution/rpm/LISTING.md", "distribution/snap/snapcraft.yaml",
    "examples/streamlit/LISTING.md",
    "integrations/adobe-express/LISTING.md",
    "integrations/dify/template/LISTING.md",
    "integrations/joomla/LISTING.md",
    "integrations/node-red/examples/scan-image.json", "integrations/raycast/LISTING.md",
    "integrations/zapier/LISTING.md",
)

# The key of a table with one entry for each region: "fr-FR".
REGION = re.compile(r"[a-z]{2,3}-[A-Z]{2}")
LINK = re.compile(r"(?<![\w.@/-])(https?://)?qrcode-ai\.com(?![\w.@-]*\w)([/?#:][^\s\"'<>)\]\\|`,*。、，；：！？）」]*)?")
DEMO = re.compile(r"https://[^\s\"'<>)]*?/(demos-v\d+(?:\.\d+)+)")
FENCE = re.compile(r"^[ \t>]*(`{3,}|~{3,})[ \t]*([\w-]*).*?^[ \t>]*\1[ \t]*$", re.M | re.S)
PASTED = {"", "text", "markdown", "md", "html"}
INLINE = re.compile(r"(`+)(?!`).+?(?<!`)\1(?!`)", re.S)
CODE = re.compile(r"<!--.*?-->|<(code|pre|script|style)\b(?![^>]*type=\"text/(?:html|markdown)\")[^>]*>.*?</\1>",
                  re.S | re.I)
ALT = re.compile(r"\balt=(\"[^\"]*\"|'[^']*'|\{`[^`]*`\})|!\[[^\]]*\](?=\()")


class Site:
    """The pages of scripts/site-pages.json."""

    def __init__(self, table):
        self.languages = table["languages"]
        self.pages = {}  # address -> (English address, language)
        every, english = (table["under_each_scanner"][k] for k in ("in_every_language", "in_english_only"))
        self.english_only = set()
        nine = self.languages[ENGLISH]
        for language, addresses in self.languages.items():
            for key in NINE:
                self.add(addresses[key], nine[key], language)
            for scanner in ("qr_scanner", "bc_scanner"):
                for path in every + (english if language == ENGLISH else []):
                    self.add(f"{addresses[scanner]}/{path}", f"{nine[scanner]}/{path}", language)
                self.english_only.update(f"{nine[scanner]}/{path}" for path in english)
        for path in table["english_pages_in_every_language"]:
            self.add(f"{SITE}/{ENGLISH}/{path}", f"{SITE}/{ENGLISH}/{path}", ENGLISH)
            for language, address in table["their_address_in_another_language"].get(path, {}).items():
                self.add(address, f"{SITE}/{ENGLISH}/{path}", language)

    def add(self, address, english, language):
        self.pages[unquote(address)] = (english, language)

    def serve(self, code):
        """The languages of the site that serve a text whose language is CODE, such as pt_BR or es-419:
        that one, else its other varieties, else English."""
        code = code.replace("_", "-")
        code = SAME.get(code, code)
        if code in self.languages:
            return {code}
        same = {language for language in self.languages if language.split("-")[0] == code.split("-")[0]}
        return same or {ENGLISH}

    def speaks(self, code):
        """Whether the site has pages in the language of CODE. A store text in Amharic has none to link."""
        languages = self.serve(code)
        return languages != {ENGLISH} or code.replace("_", "-").split("-")[0] == ENGLISH.split("-")[0]

    def held(self, languages, addresses, others=frozenset()):
        """Which of the nine pages the ADDRESSES of a text in one of LANGUAGES reach. OTHERS are the
        languages of the rest of the same file, whose links are not those of this text."""
        held = set()
        for address in addresses:
            english, language = self.pages.get(address, (None, None))
            if language not in languages:
                # A guide that exists in English only is the guide of a text in any language.
                if english not in self.english_only or language in others:
                    continue
            for key, page in self.languages[ENGLISH].items():
                if english == page:
                    held.add(key)
            for kind in ("qr", "bc"):
                scanner, app = (self.languages[ENGLISH][f"{kind}_{name}"] for name in ("scanner", "app"))
                if english.startswith(f"{scanner}/") and not f"{english}/".startswith(f"{app}/"):
                    held.add(f"{kind}_guides")
        return held


def matches(path, patterns):
    return any(fnmatch.fnmatchcase(path, pattern) or fnmatch.fnmatchcase(f"/{path}", pattern) for pattern in patterns)


def links_of(text):
    """The links to the site in TEXT, as written. A bare mention of qrcode-ai.com is no link."""
    found = []
    for match in LINK.finditer(text):
        if not match[1] and not (match[2] or "").startswith("/"):
            continue
        found.append((match[1] or "https://") + "qrcode-ai.com" + (match[2] or "").rstrip(".;:!?"))
    return found


def page_address(link):
    return unquote(re.split(r"[?#]", link)[0])


def prose(path, text):
    """TEXT without what it shows as code."""
    if path.endswith(".ipynb"):
        cells = json.loads(text)["cells"]
        text = "\n\n".join("".join(cell["source"]) for cell in cells if cell["cell_type"] == "markdown")
    if matches(path, SHEETS):
        return FENCE.sub(lambda block: block[0] if block[2] in PASTED else " ", text)
    if path.endswith(".html"):
        return html.unescape(ALT.sub(" ", CODE.sub(" ", text)))
    if path.endswith((".md", ".mdx", ".ipynb", ".nuspec")):
        return INLINE.sub(" ", FENCE.sub(" ", ALT.sub(" ", CODE.sub(" ", text))))
    return text


def strings(value):
    if isinstance(value, str):
        yield value
    elif isinstance(value, dict):
        for item in value.values():
            yield from strings(item)
    elif isinstance(value, list):
        for item in value:
            yield from strings(item)


def html_languages(files, read):
    """The `lang` that distribution/publisher/site.json gives each of its pages."""
    folder = "distribution/publisher"
    if f"{folder}/site.json" not in files:
        return {}
    config = json.loads(read(f"{folder}/site.json"))
    return {f"{folder}/{page['source']}": page["lang"] for page in config["pages"] if "lang" in page}


def parts(site, path, text, declared):
    """The texts of a file: (label, the site's languages it may link, text), one for each language."""
    if path in BY_REGION:
        for match in re.finditer(r'^  "([a-z]{2,3}-[A-Z]{2})": \{(.*?)^  \}', text, re.M | re.S):
            yield match[1], site.serve(match[1]), match[2]
        return
    if path.endswith(".json"):
        value = json.loads(text)
        if path.endswith("-translations.json"):
            for code, entry in value.items():
                yield code, site.serve(entry.get("region") or code), INLINE.sub(" ", "\n".join(strings(entry)))
            return
        if matches(path, BY_KEY):
            for code, entry in value.items():
                languages = {ENGLISH} if code == "en" else site.serve(code)
                yield code, languages, INLINE.sub(" ", "\n".join(strings(entry)))
            return
        if path == "distribution/publisher/site.json":
            for film in value.get("films", {}).values():  # a link of a film may have an address for each language
                for link in film["links"].values():
                    for code, address in link.pop("urls", {}).items():
                        yield code, {ENGLISH} if code == "en" else site.serve(code), address
        if isinstance(value, dict) and value and all(REGION.fullmatch(key) for key in value):
            for region, entry in value.items():
                yield region, site.serve(region), "\n".join(strings(entry))
            return
        if isinstance(value, list) and all(isinstance(entry, dict) and "region" in entry for entry in value):
            for entry in value:
                yield entry["region"], site.serve(entry["region"]), INLINE.sub(" ", "\n".join(strings(entry)))
            return
        text = INLINE.sub(" ", "\n".join(strings(value)))
    if path in SEVERAL:
        for language in SEVERAL[path]:
            yield language, {language}, prose(path, text)
        return
    name = re.search(r"_([a-z]{2})_([A-Z][a-zA-Z]+)\.md$", path)
    readme = re.search(r"/(?:README|scan-images)\.([a-z]{2}(?:-[A-Z]{2})?)\.(?:md|ipynb)$", path)
    lang = re.search(r"<html[^>]*\blang=\"([\w-]+)\"", text) if path.endswith(".html") else None
    if name:
        code = f"{name[1]}-{name[2]}"
    elif readme:
        code = readme[1]
    elif matches(path, BY_NAME):
        code = pathlib.PurePosixPath(path).stem
    elif matches(path, BY_FOLDER):
        code = pathlib.PurePosixPath(path).parent.name
    else:
        code = declared.get(path) or (lang and lang[1]) or "en"
    languages = {ENGLISH} if code == "en" else site.serve(code)
    yield None, languages, prose(path, text)


def tracked():
    listed = subprocess.run(["git", "ls-files", "-z"], cwd=ROOT, check=True, capture_output=True, text=True)
    return [path for path in listed.stdout.split("\0") if path]


def frozen_files():
    pins = tomllib.loads((ROOT / "distribution/releases/pins.toml").read_text(encoding="utf-8"))
    return [path for rule in pins["frozen"] for path in rule["paths"]]


def unused(files):
    """The entries of the lists above that name none of FILES: a file that moved leaves its rule behind."""
    named = [*(pattern for patterns in NOT_A_PAGE.values() for pattern in patterns), *SHORTER, *SHOW_SAMPLES,
             *OTHER_PAGES, *SEVERAL, *BY_REGION, *BY_NAME, *BY_FOLDER, *SHEETS, *AROUND, *REPORT_ONLY]
    return [("scripts/check-site-links.py", f"{pattern} names no file any more")
            for pattern in named if not any(matches(path, [pattern]) for path in files)]


def check(site, files, read, frozen=()):
    """The problems of FILES, as (path, message)."""
    problems = []
    declared = html_languages(files, read)
    set_aside = [pattern for patterns in NOT_A_PAGE.values() for pattern in patterns]
    images = [path for path in files if IMAGE_PAGE.fullmatch(path)]
    front = DEMO.search(read("README.md")) if "README.md" in files else None
    newest = max(images, key=lambda path: [int(part) for part in IMAGE_PAGE.fullmatch(path)[1].split(".")], default=None)
    for path in files:
        kept = path == newest
        if matches(path, frozen) and not kept:
            continue
        page = kept or matches(path, OTHER_PAGES) or matches(path, PAGE_NAMES) and not matches(path, set_aside)
        if not page and path not in BY_REGION and (not matches(path, LINKING) or matches(path, NO_LINK)):
            continue
        try:
            text = read(path)
        except (UnicodeDecodeError, IsADirectoryError):
            continue
        found = list(parts(site, path, text, declared))
        spoken = set().union(*(languages for _, languages, _ in found)) if path in SEVERAL else set()
        said = set()
        for label, languages, body in found:
            where = f" [{label}]" if label else ""
            links = links_of(body)
            for link in links:
                address = page_address(link)
                if address in NOT_PAGES or path in SHOW_SAMPLES and address in SAMPLES:
                    continue
                if path in SEVERAL and (link in said or said.add(link)):
                    continue  # already read, for the language before
                english, language = site.pages.get(address, (None, None))
                if english is None:
                    if re.fullmatch(re.escape(SITE) + r"/[a-z]{2,3}-[A-Z]{2}(/.*)?", address):
                        why = "is not a page of scripts/site-pages.json"
                    else:
                        why = f"names no language: link {SITE}/{sorted(languages)[0]}/…"
                    problems.append((path, f"address{where}: {link} {why}"))
                elif language not in (spoken or languages) and english not in site.english_only:
                    problems.append((path, f"language{where}: {link} is in {language}, the text is for "
                                           f"{' or '.join(sorted(spoken or languages))}"))
            if page and front:
                problems += [(path, f"demo{where}: a link opens {tag}, and README.md opens {front[1]}")
                             for tag in sorted(set(DEMO.findall(body)) - {front[1]})]
            if not page or label and not site.speaks(label):
                continue
            around = set().union(*(keys for pattern, keys in AROUND.items() if matches(path, [pattern])))
            missing = ALL - site.held(languages, map(page_address, links), spoken - languages) - around
            allowed, _ = SHORTER.get(path, (set(), ""))
            if missing - allowed:
                names = ", ".join(name for key, name in NINE.items() if key in missing - allowed)
                problems.append((path, f"complete{where}: no link to {names}"))
            if allowed - missing:
                names = ", ".join(name for key, name in NINE.items() if key in allowed - missing)
                problems.append((path, f"complete{where}: it links {names} now: take that out of SHORTER in "
                                       "scripts/check-site-links.py"))
    return problems


def together(problems):
    """The same problem in several languages of a file, once: {(path, message): its languages}."""
    found = {}
    for path, message in problems:
        rule, label, rest = re.fullmatch(r"(\w+)(?: \[([\w-]+)\])?(.*)", message, re.S).groups()
        found.setdefault((path, rule + rest), []).extend([label] if label else [])
    return found


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--strict", action="store_true", help="the files of REPORT_ONLY fail the check too")
    strict = parser.parse_args().strict
    site = Site(json.loads((ROOT / "scripts/site-pages.json").read_text(encoding="utf-8")))
    files = tracked()
    problems = unused(files)
    problems += check(site, files, lambda path: (ROOT / path).read_text(encoding="utf-8"), frozen_files())
    failing = [problem for problem in problems if strict or not matches(problem[0], REPORT_ONLY)]
    reported = [problem for problem in problems if problem not in failing]
    if reported:
        print("Reported only, another task works on these files:")
        for (path, message), labels in together(reported).items():
            print(f"  {path}: {message}" + (f" ({len(labels)}: {', '.join(labels)})" if labels else ""))
    for path, message in failing:
        print(f"{path}: {message}")
    if failing:
        raise SystemExit(f"{len(failing)} problems with the links to {SITE}")
    counts = collections.Counter(message.split()[0].rstrip(":") for _, message in reported)
    summary = ", ".join(f"{count} {rule}" for rule, count in sorted(counts.items())) or "none"
    print(f"Links to {SITE}: every public page holds. Reported only: {summary}.")


if __name__ == "__main__":
    main()
