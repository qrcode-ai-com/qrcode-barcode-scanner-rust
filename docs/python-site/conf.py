"""Sphinx configuration of the Python documentation site. The pages are Markdown."""
import os

from docutils import nodes

project = "QR Code & Barcode Scanner for Python"
author = "QR Code AI"
copyright = "2026, SuperNovae Studio"  # noqa: A001 (the name Sphinx reads)
language = "en"

extensions = ["myst_parser", "sphinx_copybutton"]
source_suffix = {".md": "markdown"}
exclude_patterns = ["_build", "LISTING.md"]
myst_heading_anchors = 3
myst_enable_extensions = ["colon_fence"]  # ::: opens a warning
copybutton_exclude = ".linenos, .gp"

html_theme = "furo"
html_title = project
html_baseurl = os.environ.get("READTHEDOCS_CANONICAL_URL", "/")
html_static_path = ["_static"]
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
    "source_directory": "docs/python-site/",
    "top_of_page_buttons": ["edit"],
    "light_css_variables": {"color-brand-primary": "#005eff", "color-brand-content": "#0047cc"},
    "dark_css_variables": {"color-brand-primary": "#7fadff", "color-brand-content": "#7fadff"},
}


def head(app, pagename, templatename, context, doctree):
    """Give _templates/page.html the description of a page and the picture of its link preview."""
    metas = doctree.findall(nodes.meta) if doctree else ()
    context["description"] = next((meta["content"] for meta in metas if meta.get("name") == "description"), "")
    context["preview"] = html_baseurl + "_static/scan-light.jpg"


def sitemap(app, error):
    """List every page: Read the Docs serves this file as the site's, and its own lists the home page only."""
    if error or app.builder.name != "dirhtml" or not html_baseurl.startswith("https://"):
        return
    pages = sorted(html_baseurl + app.builder.get_target_uri(name) for name in app.env.found_docs)
    (app.outdir / "sitemap.xml").write_text(
        '<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n'
        + "".join(f"  <url><loc>{page}</loc></url>\n" for page in pages) + "</urlset>\n", encoding="utf-8")


def setup(app):
    app.connect("html-page-context", head)
    app.connect("build-finished", sitemap)
