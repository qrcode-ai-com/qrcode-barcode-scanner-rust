"""Sphinx configuration of the Python documentation site. The pages are Markdown."""
import os

project = "QR Code & Barcode Scanner for Python"
author = "QR Code AI"
copyright = "2026, SuperNovae Studio"  # noqa: A001 (the name Sphinx reads)
language = "en"

extensions = ["myst_parser", "sphinx_copybutton"]
source_suffix = {".md": "markdown"}
exclude_patterns = ["_build", "LISTING.md"]
myst_heading_anchors = 3
copybutton_exclude = ".linenos, .gp"

html_theme = "furo"
html_title = project
html_baseurl = os.environ.get("READTHEDOCS_CANONICAL_URL", "/")
html_static_path = ["_static"]
html_css_files = ["site.css"]
html_favicon = "_static/favicon.svg"
html_show_sphinx = False
html_copy_source = False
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
