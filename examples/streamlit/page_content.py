"""What the page shows around the scanner: its languages and their texts, its pictures and Ask AI.

Every word a visitor reads is in texts/, one file per language with the same keys. The pictures are
at their absolute raw.githubusercontent.com addresses: the browser loads them from GitHub, and the
app reads no file of the repository to show them. The English pictures, Ask AI prompt and links are
those of the README.md beside this app; the tests hold both to it.
"""
import json
import pathlib
from typing import NamedTuple
from urllib.parse import quote, urlencode

# The languages of the page, as ?lang= writes them, each under its own name. English comes first: it
# serves the visitors whose language is not here.
LANGUAGES = {"en": "English", "fr": "Français", "de": "Deutsch", "es": "Español", "pt-br": "Português (Brasil)",
             "it": "Italiano", "ja": "日本語"}
TEXTS = pathlib.Path(__file__).resolve().parent / "texts"

RAW = "https://raw.githubusercontent.com/qrcode-ai-com/"
REPOSITORY = "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust"
PROFILE = RAW + ".github/main/profile/assets/"
ASSETS = RAW + "qrcode-barcode-scanner-rust/main/docs/assets/"
BRAND = ASSETS + "brand/"
BADGES = ASSETS + "actions/"


def language(asked: str | None, browser: str | None) -> str:
    """The language of the page: the one ?lang= asks for, else the browser's, else English.

    fr-CA is served in French and pt-PT in the Portuguese the page has.
    """
    for wanted in (asked, browser):
        code = (wanted or "").strip().lower().replace("_", "-")
        for one in LANGUAGES:
            if code and (code == one or code.split("-")[0] == one.split("-")[0]):
                return one
    return next(iter(LANGUAGES))


def texts_name(code: str) -> str:
    """A language as the website and the README files write it: pt-br is pt-BR."""
    name, _, region = code.partition("-")
    return f"{name}-{region.upper()}" if region else name


def texts(code: str) -> dict:
    """The texts of a language, read from the disk at each run: an update leaves no old one in memory."""
    return json.loads((TEXTS / f"{texts_name(code)}.json").read_text(encoding="utf-8"))


class Picture(NamedTuple):
    light: str
    dark: str
    link: str | None = None
    alt: str = ""

    def url(self, dark: bool) -> str:
        """The variant drawn for the page's theme."""
        return self.dark if dark else self.light


def hero(code: str, light: str, dark: str) -> Picture:
    """The banner of the README in a language, which leads to that README."""
    return Picture(f"{ASSETS}readme/heroes/scanner-hero-{code}-light.webp?v={light}",
                   f"{ASSETS}readme/heroes/scanner-hero-{code}-dark.webp?v={dark}",
                   f"{REPOSITORY}/blob/main/docs/readme/README.{code}.md")


# The banner of each language. Its description is in the texts.
BANNERS = {
    "en": Picture(PROFILE + "banner-streamlit-light.gif?v=6206958e7980",
                  PROFILE + "banner-streamlit-dark.gif?v=4fe13a27d06a", REPOSITORY),
    "fr": hero("fr", "28be6258a19a", "ddaaee31dd6f"),
    "de": hero("de", "f5529dbf65eb", "bece84574c6e"),
    "es": hero("es", "43c5e76cb044", "3d1e66a6a693"),
    "pt-br": hero("pt-BR", "639d3af10286", "39dcc9716a51"),
    "it": hero("it", "40327eb5e491", "f8e8bd6c3a9f"),
    "ja": hero("ja", "9fc481e88277", "e58f64bf2fca"),
}

# English words are drawn in these four pictures: only the English page shows them. The others show the
# sample pictures of their language in the same places.
STEPS = Picture(
    PROFILE + "how-python-light.gif?v=bb48f1698ce2", PROFILE + "how-python-dark.gif?v=60b4945fed7e",
    alt="How the Python package works, in three steps: install the package, pass an image or a camera frame "
        "to the engine inside your process, and read the report")
RETURNS = Picture(
    BRAND + "examples-mixed-light.png?v=8f49f18f6114", BRAND + "examples-mixed-dark.png?v=f17e7cda09dd",
    REPOSITORY + "#examples",
    "A QR code and Code 128 decoded from the same image, each outlined where the engine measured it")
FORMATS = Picture(
    BRAND + "formats-light.gif?v=e1461b6e7066", BRAND + "formats-dark.gif?v=5ff78a54fe52",
    REPOSITORY + "#supported-formats",
    "The code families the engine reads: QR codes, matrix and stacked codes such as Data Matrix, retail "
    "barcodes such as EAN-13, and other linear barcodes such as Code 128")
RUNTIMES = Picture(
    BRAND + "runtimes-light.png?v=6dbd5a8cf5ba", BRAND + "runtimes-dark.png?v=57c63428574b",
    REPOSITORY + "#get-started",
    "One engine in the language you write: Rust on crates.io, Node.js and the browser on npm, Python on PyPI, "
    "Go, PHP, and the qrscan command line")
# The sample that shows each family of formats, on the pages in another language.
FAMILIES = {"qr": "concert", "matrix": "skincare", "retail": "drink", "linear": "parcel"}

# (file of the logo and of the badge, name, address, query parameter that carries the prompt): the
# README's nine assistants.
ASSISTANTS = (
    ("chatgpt", "ChatGPT", "https://chatgpt.com/", "q"),
    ("claude", "Claude", "https://claude.ai/new", "q"),
    ("gemini", "Gemini", "https://gemini.google.com/", None),
    ("grok", "Grok", "https://grok.com/", "q"),
    ("perplexity", "Perplexity", "https://www.perplexity.ai/", "q"),
    ("copilot", "Copilot", "https://copilot.com/", None),
    ("deepseek", "DeepSeek", "https://chat.deepseek.com/", None),
    ("meta-ai", "Meta AI", "https://www.meta.ai/", None),
    ("qwen", "Qwen", "https://qwen.ai/", None),
)


def ask_ai_links(prompt: str) -> list[tuple[str, str, str]]:
    """(file, name, address) of each assistant, the prompt in the address where the assistant reads one."""
    return [(key, name, base + ("?" + urlencode({param: prompt}, quote_via=quote) if param else ""))
            for key, name, base, param in ASSISTANTS]


def ask_ai_badges(prompt: str) -> str:
    """The nine assistants as the README's badges, whose words are English: `Ask ChatGPT`."""
    return "\n".join(f"[![Ask {name}]({BADGES}{key}-v2.svg)]({url})" for key, name, url in ask_ai_links(prompt))
