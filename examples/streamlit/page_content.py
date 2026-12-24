"""What the page shows around the scanner: its languages and their texts, its pictures and Ask AI.

Every word a visitor reads is in texts/, one file per language with the same keys. The pictures are
at their absolute raw.githubusercontent.com addresses: the browser loads them from GitHub, and the
app reads no file of the repository to show them. The English pictures, Ask AI prompt and links are
those of the README.md beside this app; the tests hold both to it.

In a text, [label](repository) leads to the front page of the repository in the language of the page,
and [label](supported), [label](questions) and [label](guide) to its formats, its questions and the
guide. Their addresses are in front-pages.json, which examples/build-demos.py writes.
"""
import json
import pathlib
import re
from typing import NamedTuple
from urllib.parse import quote, urlencode

# The languages of the page, as ?lang= writes them, each under its own name, in the order of the first
# lines of the repository's README.md. English comes first: it serves the visitors whose language is not here.
LANGUAGES = {
    "en": "English", "fr": "Français", "de": "Deutsch", "es": "Español", "pt-br": "Português (Brasil)",
    "it": "Italiano", "id": "Bahasa Indonesia", "ja": "日本語", "ko": "한국어", "zh-cn": "简体中文", "ru": "Русский",
    "ar": "العربية", "af": "Afrikaans", "ms": "Bahasa Melayu", "ca": "Català", "cs": "Čeština", "da": "Dansk",
    "is": "Íslenska", "lt": "Lietuvių", "hu": "Magyar", "nl": "Nederlands", "nb": "Norsk bokmål",
    "pl": "Polski", "ro": "Română", "sk": "Slovenčina", "sl": "Slovenščina", "sr": "Srpski", "fi": "Suomi",
    "sv": "Svenska", "vi": "Tiếng Việt", "tr": "Türkçe", "el": "Ελληνικά", "bg": "Български",
    "uk": "Українська", "he": "עברית", "hi": "हिन्दी", "ta": "தமிழ்", "th": "ไทย", "zh-tw": "繁體中文",
}
RIGHT_TO_LEFT = {"ar", "he"}
TEXTS = pathlib.Path(__file__).resolve().parent / "texts"
FRONT_PAGES = TEXTS.parent / "front-pages.json"

RAW = "https://raw.githubusercontent.com/qrcode-ai-com/"
REPOSITORY = "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust"
PROFILE = RAW + ".github/main/profile/assets/"
ASSETS = RAW + "qrcode-barcode-scanner-rust/main/docs/assets/"
BRAND = ASSETS + "brand/"
BADGES = ASSETS + "actions/"


def language(asked: str | None, browser: str | None) -> str:
    """The language of the page: the one ?lang= asks for, else the browser's, else English.

    fr-CA is served in French and pt-PT in the Portuguese the page has. Chinese has two pages: the places
    that write traditional characters get theirs, and the others the simplified ones. Norwegian is written in
    Bokmål, for a browser that asks for no or nn too.
    """
    for wanted in (asked, browser):
        name, *rest = (wanted or "").strip().lower().replace("_", "-").split("-")
        if name == "zh":
            return "zh-tw" if {"hant", "tw", "hk", "mo"} & set(rest) and "hans" not in rest else "zh-cn"
        name = "nb" if name in ("no", "nn") else name
        for one in LANGUAGES:
            if name == one.split("-")[0]:
                return one
    return next(iter(LANGUAGES))


def plural(code: str, count: int) -> str:
    """The form of a noun after COUNT, by the name Unicode gives it: 1 code is "one", 2 codes are "other"."""
    unit, rest = count % 10, count % 100
    teen = 10 < rest < 20
    few = 2 <= unit <= 4 and not teen
    if code in ("id", "ja", "ko", "ms", "th", "vi", "zh-cn", "zh-tw"):
        return "other"
    if code == "ar":
        return ({1: "one", 2: "two"}.get(count) or
                ("few" if 3 <= rest <= 10 else "many" if rest >= 11 else "other"))
    if code == "sl":
        return {1: "one", 2: "two", 3: "few", 4: "few"}.get(rest, "other")
    if code == "he" and count == 2:
        return "two"
    # In these languages, 21 codes take the word of 1 code.
    if count == 1 or code in ("is", "lt", "ru", "sr", "uk") and unit == 1 and not teen:
        return "one"
    if code in ("pl", "ru", "uk"):
        return "few" if few else "many"
    if (code == "sr" and few or code in ("cs", "sk") and 2 <= count <= 4 or code == "lt" and unit > 1 and not teen
            or code == "ro" and (count == 0 or 1 <= rest <= 19)):
        return "few"
    return "other"


def texts_name(code: str) -> str:
    """A language as the website and the README files write it: pt-br is pt-BR."""
    name, _, region = code.partition("-")
    return f"{name}-{region.upper()}" if region else name


def texts(code: str) -> dict:
    """The texts of a language, read from the disk at each run: an update leaves no old one in memory."""
    name = texts_name(code)
    addresses = json.loads(FRONT_PAGES.read_text(encoding="utf-8")).get(name, {})
    raw = (TEXTS / f"{name}.json").read_text(encoding="utf-8")
    return json.loads(re.sub(r"\]\((\w+)\)", lambda link: f"]({addresses[link[1]]})", raw))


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


def shared(region: str) -> Picture:
    """The banner of the English README, for a language that has none of its own yet. It leads to the
    home page of QR Code AI in that language."""
    return Picture(BRAND + "scanner-hero-light.webp?v=fb84d7691c59", BRAND + "scanner-hero-dark.webp?v=b6391861e9e3",
                   f"https://qrcode-ai.com/{region}")


# The banner of each language. Its description is in the texts.
BANNERS = {
    "en": Picture(PROFILE + "banner-streamlit-light.gif?v=6206958e7980",
                  PROFILE + "banner-streamlit-dark.gif?v=4fe13a27d06a", REPOSITORY),
    "fr": hero("fr", "28be6258a19a", "ddaaee31dd6f"),
    "de": hero("de", "f5529dbf65eb", "bece84574c6e"),
    "es": hero("es", "43c5e76cb044", "3d1e66a6a693"),
    "pt-br": hero("pt-BR", "639d3af10286", "39dcc9716a51"),
    "it": hero("it", "40327eb5e491", "f8e8bd6c3a9f"),
    "id": shared("id-ID"),
    "ja": hero("ja", "9fc481e88277", "e58f64bf2fca"),
    "ko": shared("ko-KR"),
    "zh-cn": shared("zh-CN"),
    "ru": shared("ru-RU"),
    "ar": shared("ar-AE"),
    "af": shared("af-ZA"),
    "ms": shared("ms-MY"),
    "ca": shared("ca-ES"),
    "cs": shared("cs-CZ"),
    "da": shared("da-DK"),
    "is": shared("is-IS"),
    "lt": shared("lt-LT"),
    "hu": shared("hu-HU"),
    "nl": shared("nl-NL"),
    "nb": shared("no-NO"),
    "pl": shared("pl-PL"),
    "ro": shared("ro-RO"),
    "sk": shared("sk-SK"),
    "sl": shared("sl-SI"),
    "sr": shared("sr-RS"),
    "fi": shared("fi-FI"),
    "sv": shared("sv-SE"),
    "vi": shared("vi-VN"),
    "tr": shared("tr-TR"),
    "el": shared("el-GR"),
    "bg": shared("bg-BG"),
    "uk": shared("uk-UA"),
    "he": shared("he-IL"),
    "hi": shared("hi-IN"),
    "ta": shared("ta-IN"),
    "th": shared("th-TH"),
    "zh-tw": shared("zh-TW"),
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
