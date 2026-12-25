"""Sphinx configuration of the Python documentation site. The pages are Markdown.

One configuration builds seven languages, one at a time. Read the Docs has a project for each language
and gives its code in READTHEDOCS_LANGUAGE. The English pages are in this folder, the pages of another
language in the folder of its code, and languages.toml holds the words around the pages. To build one:

    READTHEDOCS_LANGUAGE=fr python -m sphinx -W -b dirhtml . /tmp/fr
"""
import gettext
import json
import os
import pathlib
import sys

from docutils import nodes
from sphinx.errors import ExtensionError
from sphinx.util import logging

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from check import LANGUAGES, headings  # noqa: E402 (the program that tests these pages)

code = os.environ.get("READTHEDOCS_LANGUAGE", "en")
words = LANGUAGES[code]
# PYTHON_SITE_ROOT shows the languages together on another address, such as a local server.
root = os.environ.get("PYTHON_SITE_ROOT", "https://qrcode-barcode-scanner.readthedocs.io/")
log = logging.getLogger(__name__)


def public(language, page=""):
    """The address of a page in a language. Every project is served under the address of the English one."""
    return f"{root}{language}/latest/{page}"


project = LANGUAGES["en"]["title"]
author = "QR Code AI"
copyright = "2026, SuperNovae Studio"  # noqa: A001 (the name Sphinx reads)
language = words["locale"]

extensions = ["myst_parser", "sphinx_copybutton"]
source_suffix = {".md": "markdown"}
exclude_patterns = ["_build", "LISTING.md", *(folder for folder in LANGUAGES if folder != "en")]
myst_heading_anchors = 3
myst_enable_extensions = ["colon_fence"]  # ::: opens a warning
copybutton_exclude = ".linenos, .gp"

html_theme = "furo"
html_title = words["title"]
# `latest` is the public version. The preview of a pull request keeps the address Read the Docs gives it.
html_baseurl = public(code)
if os.environ.get("READTHEDOCS_VERSION", "latest") != "latest":
    html_baseurl = os.environ.get("READTHEDOCS_CANONICAL_URL") or html_baseurl
html_static_path = ["_static"] if code == "en" else ["_static", f"{code}/_static"]
templates_path = ["_templates"]
html_css_files = ["site.css"]
html_favicon = "_static/favicon.svg"
html_show_sphinx = False
html_copy_source = False
html_use_index = False  # nothing is indexed: the page would be empty
html_theme_options = {
    "light_logo": "logo-light.svg",
    "dark_logo": "logo-dark.svg",
    "sidebar_hide_name": True,
    "source_repository": "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/",
    "source_branch": "main",
    "source_directory": "docs/python-site/" if code == "en" else f"docs/python-site/{code}/",
    "top_of_page_buttons": ["edit"],
    "light_css_variables": {"color-brand-primary": "#005eff", "color-brand-content": "#0047cc"},
    "dark_css_variables": {"color-brand-primary": "#7fadff", "color-brand-content": "#7fadff"},
}


class ThemeWords(gettext.NullTranslations):
    """The words of the theme that Sphinx does not translate."""

    def gettext(self, message):
        if message not in words["words"] and not message.strip().startswith("<a "):  # the name of the theme
            log.warning("languages.toml has no [%s.words] for %r", code, message)
        return words["words"].get(message, message)


def translated(html):
    """The page with the words the theme writes in English. A word it no longer writes is a warning."""
    for english, word in words.get("fixed", {}).items():
        before = html
        for start, end in ('""', "><"):
            html = html.replace(start + english + end, start + word + end)
        if html == before and english != word:
            log.warning("the theme no longer writes %r: update [%s.fixed] of languages.toml", english, code)
    return html


def anchors(app, doctree):
    """Give each heading of a translation the address of the English one, so a link holds in every language."""
    name = app.env.docname
    english = headings((HERE / f"{name}.md").read_text(encoding="utf-8"))
    sections = list(doctree.findall(nodes.section))
    if len(sections) != len(english):
        raise ExtensionError(f"{code}/{name}.md has {len(sections)} headings, the English page {len(english)}")
    for section, (_, title) in zip(sections, english):
        section["ids"] = [nodes.make_id(title)]


def alternates(page):
    """The address of a page in each language, and the one for the readers of any other language."""
    return [(row["lang"], public(other, page)) for other, row in LANGUAGES.items()] + [("x-default", public("en", page))]


def head(app, pagename, templatename, context, doctree):
    """Give _templates/page.html what it says about a page: its description, its languages, its preview."""
    metas = doctree.findall(nodes.meta) if doctree else ()
    context["description"] = next((meta["content"] for meta in metas if meta.get("name") == "description"), "")
    context["preview"] = html_baseurl + "_static/scan-light.jpg"
    context["words"] = words
    context["language"] = words["lang"]
    context["translated"] = translated
    if doctree:
        page = app.builder.get_target_uri(pagename)
        context["alternates"] = alternates(page)
        context["menu"] = [(row["lang"], row["name"], public(other, page), other == code) for other, row in LANGUAGES.items()]


def sitemap(app, error):
    """List every page in every language: Read the Docs serves the file of the English project as the
    site's, and its own lists the home page only."""
    if error or app.builder.name != "dirhtml" or code != "en":
        return
    rows = []
    for page in sorted(app.builder.get_target_uri(name) for name in app.env.found_docs):
        links = "".join(f'    <xhtml:link rel="alternate" hreflang="{lang}" href="{address}"/>\n' for lang, address in alternates(page))
        rows += [f"  <url>\n    <loc>{public(other, page)}</loc>\n{links}  </url>\n" for other in LANGUAGES]
    (app.outdir / "sitemap.xml").write_text(
        '<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"'
        ' xmlns:xhtml="http://www.w3.org/1999/xhtml">\n' + "".join(rows) + "</urlset>\n", encoding="utf-8")


def setup(app):
    app.connect("html-page-context", head)
    app.connect("build-finished", sitemap)
    if code != "en":
        app.srcdir = app.srcdir / code  # the pages only: the templates and the static files stay here
        app.translator.add_fallback(ThemeWords())
        app.connect("doctree-read", anchors, priority=400)  # before the table of contents is collected
        # The copy button has no Japanese and no Brazilian Portuguese: `messages` is its own table.
        app.add_js_file(None, body=f"messages[locale] = {json.dumps(words['copy'], ensure_ascii=False)};")
