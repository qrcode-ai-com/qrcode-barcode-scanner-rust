"""The page in each of its languages: its texts, its pictures, its links and the menu that changes them."""
import ast
import html
import importlib
import json
import pathlib
import re
import shutil
import string
import sys
import unicodedata
from urllib.parse import parse_qs, urlsplit

import pytest
from streamlit.testing.v1 import AppTest

import page_content as page
import scan_view

APP = pathlib.Path(__file__).resolve().parents[1]
ROOT = APP.parents[1]
TRANSLATED = [code for code in page.LANGUAGES if code != "en"]
TEXTS = {code: page.texts(code) for code in page.LANGUAGES}
# How the website writes the same languages, and how a text says that a page of ours is in English.
SITE = {"en": "en-US", "fr": "fr-FR", "de": "de-DE", "es": "es-ES", "pt-br": "pt-BR", "it": "it-IT", "id": "id-ID",
        "ja": "ja-JP", "ko": "ko-KR", "zh-cn": "zh-CN", "ru": "ru-RU", "ar": "ar-AE", "af": "af-ZA", "ms": "ms-MY",
        "ca": "ca-ES", "cs": "cs-CZ", "da": "da-DK", "is": "is-IS", "lt": "lt-LT", "hu": "hu-HU", "nl": "nl-NL",
        "nb": "no-NO", "pl": "pl-PL", "ro": "ro-RO", "sk": "sk-SK", "sl": "sl-SI", "sr": "sr-RS", "fi": "fi-FI",
        "sv": "sv-SE", "vi": "vi-VN", "tr": "tr-TR", "el": "el-GR", "bg": "bg-BG", "uk": "uk-UA", "he": "he-IL",
        "hi": "hi-IN", "ta": "ta-IN", "th": "th-TH", "zh-tw": "zh-TW"}
IN_ENGLISH = {"fr": "(en anglais)", "de": "(auf Englisch)", "es": "(en inglés)", "pt-br": "(em inglês)",
              "it": "(in inglese)", "id": "(dalam bahasa Inggris)", "ja": "（英語）", "ko": "(영어)", "zh-cn": "（英文）",
              "ru": "(на английском)", "ar": "(بالإنجليزية)", "af": "(in Engels)", "ms": "(dalam bahasa Inggeris)",
              "ca": "(en anglès)", "cs": "(anglicky)", "da": "(på engelsk)", "is": "(á ensku)", "lt": "(anglų kalba)",
              "hu": "(angolul)", "nl": "(in het Engels)", "nb": "(på engelsk)", "pl": "(po angielsku)",
              "ro": "(în engleză)", "sk": "(po anglicky)", "sl": "(v angleščini)", "sr": "(na engleskom)",
              "fi": "(englanniksi)", "sv": "(på engelska)", "vi": "(tiếng Anh)", "tr": "(İngilizce)",
              "el": "(στα αγγλικά)", "bg": "(на английски)", "uk": "(англійською)", "he": "(באנגלית)",
              "hi": "(अंग्रेज़ी में)", "ta": "(ஆங்கிலத்தில்)", "th": "(ภาษาอังกฤษ)", "zh-tw": "（英文）"}
FRONT_PAGES = json.loads(page.FRONT_PAGES.read_text(encoding="utf-8"))
NINE = json.loads((ROOT / "scripts" / "site-pages.json").read_text(encoding="utf-8"))["languages"]
SITE_LINK = re.compile(r"\]\((https://qrcode-ai\.com/[^)]+)\)")


def start(lang=None, locale=None):
    app = AppTest.from_file(str(APP / "streamlit_app.py"), default_timeout=120)
    if lang:
        app.query_params["lang"] = lang
    if locale:
        app.context = {"locale": locale}
    app.run()
    assert not app.exception, app.exception
    return app


def strings(value, path=()):
    """Every text of a file with its place: (("samples", "parcel", "label"), "Colis")."""
    if isinstance(value, str):
        yield path, value
        return
    for key, item in value.items() if isinstance(value, dict) else enumerate(value):
        yield from strings(item, (*path, key))


def read(app):
    """Every text of the page that Markdown can link from."""
    return [element.value for element in (*app.markdown, *app.caption)]


def scenes_of(code):
    """What the photos of a page hold, from the file that describes them: its own photos, or the English ones."""
    folder = scan_view.ASSETS / "scenes" / (code if code in scan_view.PHOTOS else "")
    return {scene["name"]: scene for scene in json.loads((folder / "scenes.json").read_text(encoding="utf-8"))["scenes"]}


# --- the texts -----------------------------------------------------------------------------------

def test_there_is_one_file_for_each_language_of_the_menu():
    names = {code: {"pt-br": "pt-BR", "zh-cn": "zh-CN", "zh-tw": "zh-TW"}.get(code, code) for code in SITE}
    assert sorted(path.stem for path in page.TEXTS.iterdir()) == sorted(names.values())
    assert list(names) == list(page.LANGUAGES) == list(page.BANNERS)
    assert {code: page.texts_name(code) for code in SITE} == names


def test_the_menu_has_the_order_of_the_front_page_of_the_repository():
    # A name keeps its words, or its signs, together with entities that the menu does not write.
    names = re.findall(r"<p align=\"center\">(.*?)</p>", (ROOT / "README.md").read_text(encoding="utf-8"), re.S)[:2]
    listed = [html.unescape(re.sub(r"<[^>]+>|&NoBreak;", "", name)).replace("\u00a0", " ").strip()
              for name in "·".join(names).split("·")]
    assert list(page.LANGUAGES.values()) == [name for name in listed if name in page.LANGUAGES.values()]


@pytest.mark.parametrize("code", TRANSLATED)
def test_every_language_holds_the_texts_of_the_english_file(code):
    # The plural forms are not the same ones in two languages: the next test reads them.
    english, texts = ({place: text for place, text in strings(TEXTS[one]) if place[0] != "found"} for one in ("en", code))
    assert list(TEXTS[code]) == list(TEXTS["en"]) and list(texts) == list(english), "the same keys, in the same order"
    for place, text in texts.items():
        # The sign between thousands is a space in French, and nothing where four digits stand together.
        assert text.strip() or place == ("thousands",), place
        values = [{name for _, name, *_ in string.Formatter().parse(one) if name} for one in (text, english[place])]
        assert values[0] == values[1], (place, "the same values")
        # A name can be the same in two languages. A sentence cannot: it was left in English.
        if len(english[place].split()) > 4 and place[0] != "families":
            assert text != english[place], place


def test_a_number_of_codes_takes_the_plural_of_the_language():
    """Each form the page can ask for is in the texts, and no other. The numbers are those of Unicode's rules."""
    for code, texts in TEXTS.items():
        assert set(texts["found"]) == {page.plural(code, count) for count in range(1, 200)}, code
        for form, text in texts["found"].items():
            # Arabic and Hebrew write one and two with the noun alone.
            values = {name for _, name, *_ in string.Formatter().parse(text) if name}
            assert values == ({"name"} if code in ("ar", "he") and form in ("one", "two") else {"count", "name"}), (code, form)
    for code, forms in {
            "en": {1: "one", 2: "other", 11: "other", 21: "other"}, "fr": {1: "one", 2: "other"},
            "ja": {1: "other", 2: "other"}, "zh-tw": {1: "other", 5: "other"},
            "pl": {1: "one", 2: "few", 4: "few", 5: "many", 12: "many", 21: "many", 22: "few", 112: "many"},
            "ru": {1: "one", 2: "few", 5: "many", 11: "many", 14: "many", 21: "one", 24: "few", 111: "many"},
            "uk": {1: "one", 3: "few", 11: "many", 12: "many", 21: "one", 25: "many", 101: "one", 112: "many"},
            "he": {1: "one", 2: "two", 3: "other", 12: "other", 22: "other"},
            "ro": {1: "one", 2: "few", 19: "few", 20: "other", 21: "other", 101: "few", 119: "few", 120: "other"},
            "cs": {1: "one", 2: "few", 4: "few", 5: "other", 22: "other"}, "sk": {3: "few", 5: "other", 23: "other"},
            "lt": {1: "one", 2: "few", 9: "few", 10: "other", 11: "other", 21: "one", 22: "few", 30: "other"},
            "sl": {1: "one", 2: "two", 3: "few", 4: "few", 5: "other", 21: "other", 101: "one", 102: "two"},
            "sr": {1: "one", 2: "few", 5: "other", 11: "other", 12: "other", 21: "one", 24: "few"},
            "is": {1: "one", 2: "other", 11: "other", 21: "one", 111: "other"}, "ms": {1: "other", 2: "other"},
            "ar": {1: "one", 2: "two", 3: "few", 10: "few", 11: "many", 99: "many", 100: "other", 102: "other",
                   103: "few"}}.items():
        assert {count: page.plural(code, count) for count in forms} == forms, code


def test_the_texts_name_what_the_scanner_can_return():
    for code, texts in TEXTS.items():
        assert list(texts["samples"]) == list(scan_view.SAMPLES), code
        assert tuple(texts["profiles"]) == scan_view.PROFILES, code
        assert list(texts["families"]) == list(page.FAMILIES), code
        assert not set(texts["formats"]) & set(scan_view.FORMATS), code
        assert set(texts["fields"]) >= set(scan_view.WIFI_FIELDS), code


def test_the_app_uses_every_text():
    """A key that no line of the app names is a text that no visitor reads."""
    named = set()
    for file in ("streamlit_app.py", "page_content.py", "scan_view.py"):
        named |= {node.value for node in ast.walk(ast.parse((APP / file).read_text(encoding="utf-8")))
                  if isinstance(node, ast.Constant) and isinstance(node.value, str)}
    assert set(TEXTS["en"]) - named == set()


@pytest.mark.parametrize("code", list(page.LANGUAGES))
def test_the_texts_are_plain_and_public(code):
    for place, text in strings(TEXTS[code]):
        assert not re.search(r"[—–]|/Users/|localhost|\b[A-Z]{2,4}-\d{1,4}\b(?<!EAN-13)(?<!EAN-8)(?<!NW-7)", text), place
        if code == "fr" and not text.startswith("https"):
            assert not re.search(r"(?<!https)(?<!http) [:;!?»]|« ", text), (place, "a line can break before this sign")


# --- the links -----------------------------------------------------------------------------------

@pytest.mark.parametrize("code", TRANSLATED)
def test_every_link_leads_to_a_page_in_the_language(code):
    nine = NINE[SITE[code]]
    linked, named = [], []
    for place, text in strings(TEXTS[code]):
        if place == ("prompt",):
            continue
        linked += SITE_LINK.findall(text)
        named += re.findall(r"\[([^\]]+)\]\(https://qrcode-ai\.com/", text)
        for address, after in re.findall(r"\]\((https://(?!qrcode-ai\.com)[^)]+)\)([^\[]*)", text):
            # A page of ours that exists in English only says so after its link, and no other page does.
            assert (IN_ENGLISH[code] in after) == (address not in FRONT_PAGES[page.texts_name(code)].values()), (place, address)
            assert address in FRONT_PAGES[page.texts_name(code)].values() or "#run-it-on-your-machine" in address, (place, address)
    assert set(linked) == set(nine.values()), "the nine pages of the language, and no other"
    assert len(set(named)) == len(named), "each link has its own words"


@pytest.mark.parametrize("code", TRANSLATED)
def test_the_front_page_of_the_language_has_the_parts_that_are_linked(code):
    name = page.texts_name(code)
    readme = (ROOT / "docs" / "readme" / f"README.{name}.md").read_text(encoding="utf-8")
    # GitHub keeps the letters, their signs and the digits of a heading, and writes a hyphen for a space.
    titles = {"".join(one for one in title.lower() if one in " -_" or unicodedata.category(one)[0] in "LMN").replace(" ", "-")
              for title in re.findall(r"^#+ (.+)$", readme, re.M)}
    text = "\n".join(text for _, text in strings(TEXTS[code]))
    anchors = re.findall(rf"/docs/readme/README\.{re.escape(name)}\.md#([^)]+)\)", text)
    assert anchors and set(anchors) <= titles
    assert f"{page.REPOSITORY}/blob/main/docs/readme/README.{name}.md " in TEXTS[code]["prompt"]
    # The front page of another language, or the English one, is never the one that is linked.
    assert set(re.findall(r"/docs/readme/README\.([\w-]+)\.md", text)) == {name}
    assert f"]({page.REPOSITORY})" not in text and f"]({page.REPOSITORY}#" not in text
    guide = FRONT_PAGES[name].get("guide")
    assert (guide is not None) == (f"/languages/{code}" in readme)
    banner = page.BANNERS[code]
    assert f"/heroes/scanner-hero-{name}-light.webp" in banner.light
    assert banner.light in readme and banner.dark in readme and f'alt="{TEXTS[code]["banner_alt"]}"' in readme


@pytest.mark.parametrize("code", list(page.LANGUAGES))
def test_an_assistant_opens_with_a_question_in_the_language(code):
    links = page.ask_ai_links(TEXTS[code]["prompt"])
    assert len([address for _, _, address in links if "?q=" in address]) == 4
    # A longer address is refused by some servers.
    assert max(len(address) for _, _, address in links) < 8000
    if code != "en":
        nine = NINE[SITE[code]]
        prompt = page.ask_ai_links(TEXTS[code]["prompt"])[0][2]
        assert set(re.findall(r"https%3A%2F%2Fqrcode-ai\.com%2F([\w-]+)%2F", prompt)) == {SITE[code]}
        assert nine["home"].endswith(SITE[code])


# --- the page ------------------------------------------------------------------------------------

@pytest.mark.parametrize("code", TRANSLATED)
def test_the_page_in_a_language(code):
    """From the title to the last picture: the texts of the language and the codes of its photos."""
    texts, app = TEXTS[code], start(code)
    scenes, own = scenes_of(code), code in scan_view.PHOTOS
    translated = {name for name, item in scan_view.SAMPLES.items() if code in item.translated}
    assert set(scenes) == translated if own else not translated
    assert "museum" not in translated or texts["samples"]["museum"]["alt"] == scenes["museum"]["alt"]
    assert app.title[0].value == texts["title"] and app.selectbox(key="language").value == code
    assert [button.label for button in app.button] == [
        *(words["label"] for words in texts["samples"].values()), texts["upload"]]
    assert [header.value for header in app.subheader] == [texts[key] for key in (
        "links_title", "ask_title", "steps_title", "returns_title", "formats_title", "runtimes_title")]
    assert set(NINE[SITE[code]].values()) <= {link for text in read(app) for link in SITE_LINK.findall(text)}
    # Nothing of the English page is left: neither its sentences nor its pictures with English words.
    english = {text for place, text in strings(TEXTS["en"]) if len(text.split()) > 4 and place[0] != "families"}
    assert not english & set(read(app))
    addresses = [image.proto.imgs[0].url for image in app.get("image")]
    assert page.BANNERS[code].light in addresses
    assert not {page.STEPS.light, page.RETURNS.light, page.FORMATS.light, page.RUNTIMES.light} & set(addresses)

    for name, item in scan_view.SAMPLES.items():
        if name != "parcel":
            app.button(key=f"sample-{name}").click().run()
        assert not app.exception and item.place(code) == (f"scenes/{code}" if name in translated else item.folder)
        listed = scan_view.rows(json.loads(app.json[0].value))
        if name == "coffee-without-code":
            assert not listed and [warning.value for warning in app.warning] == [texts["nothing"]]
            assert texts["nothing_help"] in read(app)
            continue
        assert not app.warning, name
        label = texts["sample_name"].format(label=texts["samples"][name]["label"])
        found = texts["found"][page.plural(code, len(listed))]
        assert app.success[0].value == found.format(count=len(listed), name=label)
        if name in scenes:
            assert sorted((row["format"], row["text"]) for row in listed) == sorted(
                (one["symbology"], one["text"]) for one in scenes[name]["codes"])


def test_every_folder_of_translated_photos_is_shown():
    """A page describes the photos it shows: a new folder needs its descriptions in the texts, then its name here.

    The folder of a region, such as fr-ca, belongs to the site: the app has one page for each language."""
    folders = {folder.parent.name for folder in (scan_view.ASSETS / "scenes").glob("*/scenes.json")}
    assert scan_view.PHOTOS == folders & set(page.LANGUAGES)
    assert folders - scan_view.PHOTOS == {"es-mx", "fr-ca", "pt-pt", "zh-hk"}
    for name, item in scan_view.SAMPLES.items():
        assert item.translated <= {folder for folder in folders if (scan_view.ASSETS / "scenes" / folder / item.file).is_file()}, name


@pytest.mark.parametrize("code", sorted(scan_view.PHOTOS - scan_view.MUSEUMS))
def test_the_photos_of_a_country_are_the_ones_described(code):
    """The words that a screen reader says are those of the file that describes the photo."""
    for name, scene in scenes_of(code).items():
        assert TEXTS[code]["samples"][name]["alt"] == scene["alt"], name


@pytest.mark.parametrize("code", sorted(scan_view.PHOTOS))
def test_the_photos_of_a_language_read_in_the_other_profiles(code):
    folder = scan_view.ASSETS / "scenes" / code
    for scene in json.loads((folder / "scenes.json").read_text(encoding="utf-8"))["scenes"]:
        data = (folder / scene["image"]["file"]).read_bytes()
        expected = sorted(one["text"] for one in scene["codes"])
        for profile in ("frame", "full"):  # the page has read them in the first one
            report = scan_view.scan(data, profile, 0)
            assert sorted(row["text"] for row in scan_view.rows(report)) == expected, (scene["name"], profile)
        again = scan_view.scan(scan_view.marked(data, report), "full", 0)
        assert sorted(row["text"] for row in scan_view.rows(again)) == expected, (scene["name"], "marked")


@pytest.mark.parametrize("code", TRANSLATED)
def test_the_upload_field_and_its_messages(code):
    texts, app = TEXTS[code], start(code)
    app.button(key="upload").click().run()
    assert app.file_uploader(key="file").label == texts["upload_label"] and app.info[0].value == texts["upload_wait"]
    # Streamlit's own words are covered by a style sheet that holds the ones of the page.
    [style] = [element.proto.body for element in app.get("html") if ".st-key-file" in element.proto.body]
    for key in ("upload_browse", "upload_limit", "upload_refused"):
        assert json.dumps(texts[key].format(megabytes=8), ensure_ascii=False) in style, key
    app.file_uploader(key="file").set_value(("notes.png", b"this is not an image", "image/png")).run()
    assert app.error[0].value == f"{texts['error_no_image']} [QRS-001]"
    app.file_uploader(key="file").set_value(("wide.png", (wide := wide_png()), "image/png")).run()
    side = f"4{texts['thousands']}096"
    assert app.error[0].value == texts["error_dimensions"].format(side=side, megapixels=16) + " [QRS-002]", len(wide)


def wide_png():
    import io

    from PIL import Image
    buffer = io.BytesIO()
    Image.new("RGB", (5000, 8), "white").save(buffer, format="PNG")
    return buffer.getvalue()


# --- the film ------------------------------------------------------------------------------------

def test_the_film_is_the_one_of_the_python_package():
    films = json.loads((ROOT / "distribution" / "readme-films.json").read_text(encoding="utf-8"))
    assert films["python"]["film"] == page.FILM and "examples/streamlit/README.md" in films["python"]["pages"]
    for code, texts in TEXTS.items():
        assert texts["film_player"].count("]({film})") == 1, code


@pytest.mark.parametrize(("code", "captions"), [
    ("en", None), ("fr", "fr"), ("pt-br", "pt-BR"), ("zh-tw", "zh-TW"), ("he", "iw"), ("nb", "no")])
def test_the_player_is_on_the_page_after_a_click_only(code, captions):
    texts, app = TEXTS[code], start(code)
    [panel] = [one for one in app.expander if one.label == texts["film_open"]]
    assert not app.get("iframe") and texts["film_player"].format(film=page.FILM) in read(app)
    assert not any("youtube-nocookie" in text for text in read(app))
    app.session_state.film = True
    app.run()
    assert not app.exception, app.exception
    [player] = app.get("iframe")
    address = urlsplit(player.proto.src)
    assert (address.hostname, address.path) == ("www.youtube-nocookie.com", "/embed/" + page.FILM.partition("=")[2])
    assert parse_qs(address.query) == {"hl": [page.texts_name(code)]} | (
        {"cc_lang_pref": [captions], "cc_load_policy": ["1"]} if captions else {})
    assert player.proto.alt == texts["film_title"]


# --- the choice of the language ------------------------------------------------------------------

def test_the_address_wins_over_the_browser_and_english_serves_the_others():
    for asked, browser, expected in (
            (None, None, "en"), (None, "en-GB", "en"), (None, "fr-CA", "fr"), (None, "ja", "ja"), (None, "fr_FR", "fr"),
            (None, "cy-GB", "en"), (None, "de-AT", "de"), (None, "es-419", "es"), (None, "it-CH", "it"),
            (None, "pt-BR", "pt-br"), (None, "pt-PT", "pt-br"), ("pt-BR", "de-DE", "pt-br"), (None, "tr-TR", "tr"),
            (None, "ar", "ar"), (None, "ar-EG", "ar"), (None, "nl-BE", "nl"), (None, "sv-FI", "sv"), (None, "ru-KZ", "ru"),
            (None, "uk-UA", "uk"), (None, "he-IL", "he"), (None, "ro-MD", "ro"), (None, "el-CY", "el"), (None, "cs-CZ", "cs"),
            (None, "hi-IN", "hi"), (None, "da-DK", "da"), (None, "fi-FI", "fi"),
            (None, "nb-NO", "nb"), (None, "no", "nb"), (None, "nn-NO", "nb"), (None, "bg-BG", "bg"), (None, "ms-SG", "ms"),
            (None, "lt-LT", "lt"), (None, "sk-SK", "sk"), (None, "sl-SI", "sl"),
            (None, "sr-RS", "sr"), (None, "ca-ES", "ca"), (None, "is-IS", "is"),
            (None, "af-ZA", "af"), (None, "ta-IN", "ta"), (None, "ta-LK", "ta"),
            # Chinese: traditional characters in Taiwan, Hong Kong and Macao, simplified ones elsewhere.
            (None, "zh-CN", "zh-cn"), (None, "zh", "zh-cn"), (None, "zh-SG", "zh-cn"), (None, "zh-Hans-HK", "zh-cn"),
            (None, "zh-TW", "zh-tw"), (None, "zh-HK", "zh-tw"), (None, "zh-MO", "zh-tw"), (None, "zh-Hant", "zh-tw"),
            ("zh-tw", "zh-CN", "zh-tw"), ("zh-CN", "zh-TW", "zh-cn"),
            ("ja", "fr-FR", "ja"), ("en", "fr-FR", "en"), ("FR", "ja-JP", "fr"),
            ("cy", "ja-JP", "ja"), ("tr", "ja-JP", "tr"), ("", "ja-JP", "ja"), ("../fr", None, "en"), ("english", None, "en")):
        assert page.language(asked, browser) == expected, (asked, browser)
    assert start(locale="ja-JP").title[0].value == TEXTS["ja"]["title"]
    assert start("fr", "ja-JP").title[0].value == TEXTS["fr"]["title"]


def test_the_page_says_its_language_and_its_direction():
    """The browser and a screen reader take both from the root of the page. Arabic and Hebrew are written from
    right to left."""
    for code, root in (("ar", {"lang": "ar", "dir": "rtl"}), ("he", {"lang": "he", "dir": "rtl"}),
                       ("zh-tw", {"lang": "zh-TW", "dir": "ltr"}), ("fr", {"lang": "fr", "dir": "ltr"})):
        [script] = [element.proto.body for element in start(code).get("html") if "<script>" in element.proto.body]
        assert f"Object.assign(document.documentElement, {json.dumps(root)})" in script, code


def test_the_menu_writes_the_address_and_keeps_what_the_visitor_chose():
    app = start(locale="ja-JP")
    menu = app.selectbox(key="language")
    assert menu.options == list(page.LANGUAGES.values()) and "lang" not in app.query_params
    app.button(key="sample-market").click().run()
    app.selectbox(key="profile").set_value("full").run()
    app.selectbox(key="language").set_value("fr").run()
    assert not app.exception and app.query_params["lang"] == "fr"
    assert app.title[0].value == TEXTS["fr"]["title"] and app.selectbox(key="profile").value == "full"
    assert app.success[0].value == "5 codes trouvés dans «\u00a0Marché\u00a0»."
    assert "PAYE 14,50" in [element.value for element in app.code]


def test_english_is_a_choice_that_the_browser_does_not_take_back():
    app = start(locale="fr-FR")
    app.selectbox(key="language").set_value("en").run()
    assert app.query_params["lang"] == "en" and app.title[0].value == TEXTS["en"]["title"]


# --- after an update of the hosted app -----------------------------------------------------------

@pytest.fixture
def hosted(tmp_path, monkeypatch):
    """A folder of its own for the app, as a host holds it, in which a test writes one version, then the next."""
    folder = tmp_path / "examples" / "streamlit"
    folder.mkdir(parents=True)
    (tmp_path / "docs").mkdir()
    (tmp_path / "docs" / "assets").symlink_to(scan_view.ASSETS, target_is_directory=True)
    monkeypatch.syspath_prepend(str(folder))
    for name in ("page_content", "scan_view"):
        monkeypatch.delitem(sys.modules, name)
    yield folder
    # monkeypatch puts the two modules of this folder back.


def run_hosted(folder, lang):
    app = AppTest.from_file(str(folder / "streamlit_app.py"), default_timeout=120)
    app.query_params["lang"] = lang
    app.run()
    assert not app.exception, app.exception
    return app


def test_the_version_before_in_memory_stops_no_language(hosted):
    """A host can keep the helpers of the version before in memory. That version had no language: its
    helpers know no text, and the folder of texts did not exist."""
    (hosted / "page_content.py").write_text('SITE = "https://qrcode-ai.com/en-US/"\nPROMPT = "How do I run this?"\n')
    (hosted / "scan_view.py").write_text('PROFILES = {"fast": "Fast"}\nSAMPLES = {"Parcel": None}\n')
    old = [importlib.import_module(name) for name in ("page_content", "scan_view")]
    assert [module.__file__ for module in old] == [str(hosted / "page_content.py"), str(hosted / "scan_view.py")]
    for name in ("page_content.py", "scan_view.py", "streamlit_app.py", "front-pages.json"):
        shutil.copy(APP / name, hosted / name)
    shutil.copytree(APP / "texts", hosted / "texts")
    for code in page.LANGUAGES:
        assert run_hosted(hosted, code).title[0].value == TEXTS[code]["title"]
    assert [sys.modules[name] for name in ("page_content", "scan_view")] == old, "the same modules, read again"


def test_a_text_changed_by_an_update_is_the_one_shown(hosted):
    """The texts are read at each run, so no earlier version of one stays in memory."""
    for name in ("page_content.py", "scan_view.py", "streamlit_app.py", "front-pages.json"):
        shutil.copy(APP / name, hosted / name)
    shutil.copytree(APP / "texts", hosted / "texts")
    assert run_hosted(hosted, "fr").title[0].value == TEXTS["fr"]["title"]
    file = hosted / "texts" / "fr.json"
    file.write_text(json.dumps({**TEXTS["fr"], "title": "Un titre neuf"}, ensure_ascii=False), encoding="utf-8")
    assert run_hosted(hosted, "fr").title[0].value == "Un titre neuf"
