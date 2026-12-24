"""The node in every language ComfyUI has beside English: names, tooltips, help pages, result box.

The Python node is the English source. A language that misses a text, keeps an English one, renames
a key or links the pages of another country fails here. In the scanner repository the addresses and
the photographs are compared with their source; the repository of the node does not hold them.
"""
import copy
import json
import re

import numpy as np
import pytest
import torch
from PIL import Image, ImageOps

from conftest import NODE_ROOT

NODE = "QRCodeAIScanCodes"
# ComfyUI's name for each language, and the country whose pages of QR Code AI its help links.
REGIONS = {"ar": "ar-AE", "de": "de-DE", "es": "es-ES", "fa": None, "fr": "fr-FR", "he": "he-IL", "it": "it-IT",
           "ja": "ja-JP", "ko": "ko-KR", "pt-BR": "pt-BR", "ru": "ru-RU", "tr": "tr-TR", "zh": "zh-CN", "zh-TW": "zh-TW"}
LANGUAGES = sorted(REGIONS)
RIGHT_TO_LEFT = {"ar", "fa", "he"}
PROFILES = ("fast", "frame", "full")
SITE = "https://qrcode-ai.com"
SCENES = "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/docs/assets/scenes/"
REPOSITORY = NODE_ROOT.parents[1]
SITE_PAGES = REPOSITORY / "scripts/site-pages.json"
PHOTOGRAPHS = REPOSITORY / "docs/assets/scenes"
HELP = NODE_ROOT / "web/docs" / NODE
# Under each of the two scanners, the site has a guide to this node, in every language.
GUIDE = "integrations/comfyui"


def names_of(language):
    return json.loads((NODE_ROOT / f"locales/{language}/nodeDefs.json").read_text(encoding="utf-8"))


def help_of(language):
    return (HELP / f"{language}.md").read_text(encoding="utf-8")


def box_texts():
    """The table of web/scan-result.js, written so that it is JSON too."""
    source = (NODE_ROOT / "web/scan-result.js").read_text(encoding="utf-8")
    return json.loads(re.search(r"^const TEXTS = (\{.*?^\});", source, re.M | re.S)[1])


def english(node):
    """The texts of the real node, in the shape of a language file."""
    declared = node.INPUT_TYPES()
    inputs = {**declared["required"], **declared["optional"]}
    outputs = zip(node.RETURN_NAMES, node.OUTPUT_TOOLTIPS, strict=True)
    return {
        "description": node.DESCRIPTION,
        "inputs": {key: {"name": key, "tooltip": spec[1]["tooltip"]} for key, spec in inputs.items()},
        "outputs": {str(slot): {"name": key, "tooltip": tooltip} for slot, (key, tooltip) in enumerate(outputs)},
    }


def problems_in_names(source, display_name, names):
    """What is wrong with one nodeDefs.json, against the real node."""
    found = []
    if set(names) != {NODE}:
        return [f"nodes: {sorted(names)}"]
    texts = names[NODE]
    if set(texts) != {"display_name", "description", "inputs", "outputs"}:
        return [f"entries: {sorted(texts)}"]
    pairs = [("display_name", texts["display_name"], display_name), ("description", texts["description"], source["description"])]
    for part in ("inputs", "outputs"):
        if set(texts[part]) != set(source[part]):
            found.append(f"{part}: {sorted(texts[part])}, the node has {sorted(source[part])}")
            continue
        for key, slot in texts[part].items():
            if set(slot) != {"name", "tooltip"}:
                found.append(f"{part}.{key}: {sorted(slot)}")
                continue
            pairs += [(f"{part}.{key}.name", slot["name"], None), (f"{part}.{key}.tooltip", slot["tooltip"], source[part][key]["tooltip"])]
        labels = [slot.get("name") for slot in texts[part].values()]
        if len(set(labels)) != len(labels):
            found.append(f"{part}: two of them have one name")
    for where, text, original in pairs:
        if not isinstance(text, str) or not text.strip():
            found.append(f"{where}: empty")
        elif text == original:
            found.append(f"{where}: still in English")
        # vue-i18n reads these four signs as code, and a name with one of them breaks.
        elif re.search(r"[{}@|]", text):
            found.append(f"{where}: a sign that vue-i18n reads as code")
        elif "\u2014" in text or re.search("[\u202a-\u202e\u2066-\u2069]", text):
            found.append(f"{where}: an em dash or a hidden direction sign")
    tooltip = texts["inputs"].get("profile", {}).get("tooltip", "")
    found += [f"inputs.profile.tooltip: no {profile}" for profile in PROFILES if not re.search(rf"\b{profile}\b", tooltip)]
    if "0" not in texts["inputs"].get("budget_ms", {}).get("tooltip", ""):
        found.append("inputs.budget_ms.tooltip: does not say what 0 does")
    return found


def problems_in_help(language, names, page):
    """What is wrong with one help page, against the names ComfyUI shows and the country of its links."""
    found, texts = [], names[NODE]
    region = REGIONS[language]
    if f"\n# {texts['display_name']}\n" not in f"\n{page}":
        found.append("the title is not the name of the node")
    keys = {key: slot["name"] for key, slot in texts["inputs"].items()}
    keys |= {key: texts["outputs"][str(slot)]["name"] for slot, key in enumerate(("texts", "report_json", "matches", "count"))}
    for key, name in keys.items():
        if not re.search(rf"^(?:- )?\*\*{re.escape(name)}\*\* ?[(（]`{key}`[)）]<br>\S", page, re.M):
            found.append(f"{key}: the name on the screen and its key are not explained together")
    found += [f"no profile {profile}" for profile in PROFILES if f"`{profile}`" not in page]
    held = f"{SITE}/{region}" if region else "https://qrc-ai.com/76xMa"
    result = f"image 1: 2 found: qr_code '{held}', code128 'STOCK-4827'\nexpected 'STOCK-4827': found"
    if f"```text\n{result}\n```" not in page:
        found.append("the two lines of the result are not those of its photograph")
    links = re.findall(r"(?<!!)\[[^\]]+\]\(([^)\s]+)\)", page)
    if page.count("](") != len(links) + 1:
        found.append("a link or a picture is broken")
    pages = [link for link in links if link.startswith(SITE)]
    if region:
        if [link for link in pages if not re.match(rf"{SITE}/{region}(?:/|$)", link)]:
            found.append("a link leads to the pages of another country")
        if (len(pages), len(set(pages))) != (9, 9):
            found.append(f"{len(set(pages))} pages of QR Code AI are linked, not nine")
        scanners = {link.removesuffix(f"/{GUIDE}") for link in pages if link.endswith(f"/{GUIDE}")}
        if len(scanners) != 2 or not scanners < set(pages):
            found.append("the guides to this node, one under each of the two scanners")
    elif pages != [f"{SITE}/en-US"]:
        found.append("a page without a site in its language links more than the home page")
    others = [link for link in links if not link.startswith(SITE)]
    if len(others) != 1 or not re.fullmatch(re.escape(SCENES) + r"(?:[a-z-]+/)?parcel\.jpg", others[0]):
        found.append(f"the photograph to download: {others}")
    if re.findall(r"!\[[^\]]{20,}\]\(([^)]+)\)", page) != [f"{NODE}/{language}.webp"]:
        found.append("the picture or its description")
    if language in RIGHT_TO_LEFT:
        # ComfyUI pads a list on the left only, and gives the panel no direction.
        if not (page.startswith('<div dir="rtl">\n\n') and page.endswith("\n\n</div>\n")):
            found.append("no right-to-left direction")
        if '<div dir="ltr">\n\n```text\n' not in page:
            found.append("the result does not read from left to right")
        if re.search(r"^(?:- |\d+\. )", page, re.M):
            found.append("a list, whose numbers are cut at the edge of the panel")
    elif "dir=" in page:
        found.append("a direction in a left-to-right page")
    if "\u2014" in page:
        found.append("an em dash")
    return found


@pytest.fixture(scope="module")
def node(node_package):
    return node_package.NODE_CLASS_MAPPINGS[NODE]


@pytest.fixture(scope="module")
def display_name(node_package):
    return node_package.NODE_DISPLAY_NAME_MAPPINGS[NODE]


def test_every_language_of_comfyui_has_its_files_and_no_other():
    assert sorted(path.name for path in (NODE_ROOT / "locales").iterdir()) == LANGUAGES
    for folder in (NODE_ROOT / "locales").iterdir():
        assert [path.name for path in folder.iterdir()] == ["nodeDefs.json"], folder.name
    for kind in ("md", "webp"):
        assert sorted(path.stem for path in HELP.glob(f"*.{kind}")) == LANGUAGES, kind


@pytest.mark.parametrize("language", LANGUAGES)
def test_the_names_and_tooltips_cover_the_real_node(node, display_name, language):
    assert problems_in_names(english(node), display_name, names_of(language)) == []


@pytest.mark.parametrize("language", LANGUAGES)
def test_the_help_page_names_what_the_reader_sees(language):
    assert problems_in_help(language, names_of(language), help_of(language)) == []


def test_no_language_repeats_the_texts_of_another():
    for read in (lambda language: names_of(language)[NODE]["description"], help_of):
        assert len({read(language) for language in LANGUAGES}) == len(LANGUAGES)


@pytest.mark.parametrize("language", LANGUAGES)
def test_the_picture_of_the_help_page_is_small(language):
    path = HELP / f"{language}.webp"
    with Image.open(path) as picture:
        assert (picture.format, picture.size) == ("WEBP", (480, 320)) and path.stat().st_size < 40_000


def test_the_result_box_speaks_the_same_languages():
    texts = box_texts()
    assert sorted(texts) == sorted(["en", *LANGUAGES])
    for language, pair in texts.items():
        assert len(pair) == 2 and all(text.strip() for text in pair), language
        assert language == "en" or not set(pair) & set(texts["en"]), language
    source = (NODE_ROOT / "web/scan-result.js").read_text(encoding="utf-8")
    assert set(json.loads(re.search(r"^const RIGHT_TO_LEFT = (\[.*\]);", source, re.M)[1])) == RIGHT_TO_LEFT
    # The documented way to read the language of the interface.
    assert 'app.extensionManager?.setting?.get("Comfy.Locale")' in source


def nine_pages(region):
    """The nine pages a help page links in that country: its guides are those to this node."""
    site = json.loads(SITE_PAGES.read_text(encoding="utf-8"))
    assert GUIDE in site["under_each_scanner"]["in_every_language"]
    pages = site["languages"][region]
    return {**pages, "qr_guides": f"{pages['qr_scanner']}/{GUIDE}", "bc_guides": f"{pages['bc_scanner']}/{GUIDE}"}


@pytest.mark.skipif(not SITE_PAGES.is_file(), reason="the list of pages is in the scanner repository")
@pytest.mark.parametrize("language", [language for language in LANGUAGES if REGIONS[language]])
def test_the_nine_links_are_the_pages_of_that_country(language):
    linked = re.findall(rf"\]\(({SITE}[^)\s]*)\)", help_of(language))
    assert sorted(linked) == sorted(nine_pages(REGIONS[language]).values())


@pytest.mark.skipif(not SITE_PAGES.is_file(), reason="the list of pages is in the scanner repository")
@pytest.mark.parametrize("page", ["README.md", f"web/docs/{NODE}.md"])
def test_an_english_page_links_the_english_guides_to_this_node(page):
    text, pages = (NODE_ROOT / page).read_text(encoding="utf-8"), nine_pages("en-US")
    assert set(re.findall(rf"\]\(({SITE}[^)\s]*/integrations[^)\s]*)\)", text)) == {pages["qr_guides"], pages["bc_guides"]}
    assert not re.search(rf"{SITE}/(?!en-US\b)", text)


@pytest.mark.skipif(not PHOTOGRAPHS.is_dir(), reason="the photographs are in the scanner repository")
@pytest.mark.parametrize("language", LANGUAGES)
def test_the_photograph_gives_the_two_lines_of_the_help_page(node, language):
    page = help_of(language)
    folder = PHOTOGRAPHS / re.search(re.escape(SCENES) + r"([a-z-]+/)?parcel\.jpg", page).expand(r"\1")
    assert (folder / "parcel-thumb.webp").read_bytes() == (HELP / f"{language}.webp").read_bytes()
    image = ImageOps.exif_transpose(Image.open(folder / "parcel.jpg")).convert("RGB")
    tensor = torch.from_numpy(np.array(image).astype(np.float32) / 255.0)[None,]
    shown = node().scan(tensor, "fast", 0, "STOCK-4827")["ui"]["text"][0]
    assert f"```text\n{shown}\n```" in page


def change(names, path, value):
    """A copy of a language file with one entry changed, or taken out when VALUE is None."""
    names = copy.deepcopy(names)
    place = names[NODE]
    for step in path[:-1]:
        place = place[step]
    if value is None:
        del place[path[-1]]
    else:
        place[path[-1]] = value
    return names


@pytest.mark.parametrize("path, value, message", [
    (("inputs", "expected_text"), None, "inputs:"),
    (("outputs", "3"), None, "outputs:"),
    (("inputs", "budget"), {"name": "x", "tooltip": "y"}, "inputs:"),
    (("inputs", "image", "tooltip"), None, "inputs.image"),
    (("inputs", "image", "tooltip"), "The images to read. Every image of the batch is scanned.", "still in English"),
    (("display_name",), "Scan QR Codes and Barcodes", "still in English"),
    (("description",), " ", "empty"),
    (("outputs", "0", "name"), "a {name}", "vue-i18n"),
    (("outputs", "0", "name"), "nombre de codes", "one name"),
    (("inputs", "profile", "tooltip"), "rapide, image ou complet", "no fast"),
    (("inputs", "budget_ms", "tooltip"), "Temps maximal par image.", "what 0 does"),
])
def test_a_fault_in_the_names_is_found(node, display_name, path, value, message):
    faulty = change(names_of("fr"), path, value)
    assert message in "\n".join(problems_in_names(english(node), display_name, faulty))


@pytest.mark.parametrize("language, old, new, message", [
    ("fr", "https://qrcode-ai.com/fr-FR/scanner-qr-code/app", "https://qrcode-ai.com/fr-CA/scanner-qr-code/app", "another country"),
    ("fr", "https://qrcode-ai.com/fr-FR/scanner-qr-code/app", "https://qrcode-ai.com/fr-FR", "not nine"),
    ("fr", "/scanner-qr-code/integrations/comfyui)", "/scanner-qr-code/integrations)", "guides to this node"),
    ("ja", "/integrations/comfyui)", "/integrations/n8n)", "guides to this node"),
    ("fr", "**texte attendu** (`expected_text`)<br>", "**texte voulu** (`expected_text`)<br>", "expected_text"),
    ("fr", "`budget_ms`", "`budget`", "budget_ms"),
    ("fr", "expected 'STOCK-4827': found", "attendu 'STOCK-4827' : trouvé", "two lines"),
    ("fr", "# Scanner QR code et code-barres", "# Scanner QR code", "title"),
    ("fr", "scenes/fr/parcel.jpg", "scenes/fr/other.jpg", "photograph"),
    ("fr", "fr.webp", "de.webp", "picture"),
    ("fa", "https://qrcode-ai.com/en-US", "https://qrcode-ai.com/ar-AE", "without a site"),
    ("ar", '<div dir="rtl">', "<div>", "direction"),
    ("ar", "\n1\\. ", "\n1. ", "cut at the edge"),
    ("he", '<div dir="ltr">', "<div>", "left to right"),
])
def test_a_fault_in_a_help_page_is_found(language, old, new, message):
    page = help_of(language)
    assert old in page
    assert message in "\n".join(problems_in_help(language, names_of(language), page.replace(old, new, 1)))
