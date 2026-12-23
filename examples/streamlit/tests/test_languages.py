"""The page in each of its languages: its texts, its pictures, its links and the menu that changes them."""
import ast
import importlib
import json
import pathlib
import re
import shutil
import string
import sys

import pytest
from streamlit.testing.v1 import AppTest

import page_content as page
import scan_view

APP = pathlib.Path(__file__).resolve().parents[1]
ROOT = APP.parents[1]
TRANSLATED = [code for code in page.LANGUAGES if code != "en"]
TEXTS = {code: page.texts(code) for code in page.LANGUAGES}
# How the website writes the same languages, and how a text says that a page of ours is in English.
SITE = {"en": "en-US", "fr": "fr-FR", "de": "de-DE", "es": "es-ES", "pt-br": "pt-BR", "it": "it-IT", "ja": "ja-JP"}
IN_ENGLISH = {"fr": "(en anglais)", "de": "(auf Englisch)", "es": "(en inglés)", "pt-br": "(em inglês)",
              "it": "(in inglese)", "ja": "（英語）"}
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


# --- the texts -----------------------------------------------------------------------------------

def test_there_is_one_file_for_each_language_of_the_menu():
    names = {"en": "en", "fr": "fr", "de": "de", "es": "es", "pt-br": "pt-BR", "it": "it", "ja": "ja"}
    assert sorted(path.stem for path in page.TEXTS.iterdir()) == sorted(names.values())
    assert list(names) == list(page.LANGUAGES) == list(SITE) == list(page.BANNERS)


@pytest.mark.parametrize("code", TRANSLATED)
def test_every_language_holds_the_texts_of_the_english_file(code):
    english, texts = (dict(strings(TEXTS[one])) for one in ("en", code))
    assert list(texts) == list(english), "the same keys, in the same order"
    for place, text in texts.items():
        # The sign between thousands is a space in French, and nothing where four digits stand together.
        assert text.strip() or place == ("thousands",), place
        values = [{name for _, name, *_ in string.Formatter().parse(one) if name} for one in (text, english[place])]
        assert values[0] == values[1], (place, "the same values")
        # A name can be the same in two languages. A sentence cannot: it was left in English.
        if len(english[place].split()) > 4 and place[0] != "families":
            assert text != english[place], place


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
        # The only page of ours that these texts link in English says so after its link.
        in_english = re.findall(r"\]\([^)]*#run-it-on-your-machine\)(.*)", text)
        assert all(IN_ENGLISH[code] in after for after in in_english), place
        for address in re.findall(r"\]\((https://(?!qrcode-ai\.com)[^)]+)\)", text):
            assert f"/docs/readme/README.{page.texts_name(code)}.md" in address or "#run-it-on-your-machine" in address, place
    assert set(linked) == set(nine.values()), "the nine pages of the language, and no other"
    assert len(set(named)) == len(named), "each link has its own words"


@pytest.mark.parametrize("code", TRANSLATED)
def test_the_readme_of_the_language_has_the_parts_that_are_linked(code):
    name = page.texts_name(code)
    readme = (ROOT / "docs" / "readme" / f"README.{name}.md").read_text(encoding="utf-8")
    titles = {re.sub(r"[^\w -]", "", title.lower()).replace(" ", "-") for title in re.findall(r"^#+ (.+)$", readme, re.M)}
    anchors = [anchor for _, text in strings(TEXTS[code]) for anchor in re.findall(rf"README\.{name}\.md#([^)]+)\)", text)]
    assert anchors and set(anchors) <= titles
    banner = page.BANNERS[code]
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
    folder = scan_view.ASSETS / "scenes" / code
    scenes = {scene["name"]: scene for scene in json.loads((folder / "scenes.json").read_text(encoding="utf-8"))["scenes"]}
    assert set(scenes) == {name for name, item in scan_view.SAMPLES.items() if item.translated}
    assert texts["samples"]["museum"]["alt"] == scenes["museum"]["alt"]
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
        assert not app.exception and item.place(code) == (f"scenes/{code}" if name in scenes else item.folder)
        listed = scan_view.rows(json.loads(app.json[0].value))
        if name == "coffee-without-code":
            assert not listed and [warning.value for warning in app.warning] == [texts["nothing"]]
            assert texts["nothing_help"] in read(app)
            continue
        assert not app.warning, name
        key = "found_one" if len(listed) == 1 else "found_many"
        label = texts["sample_name"].format(label=texts["samples"][name]["label"])
        assert app.success[0].value == texts[key].format(count=len(listed), name=label)
        if name in scenes:
            assert sorted((row["format"], row["text"]) for row in listed) == sorted(
                (one["symbology"], one["text"]) for one in scenes[name]["codes"])


@pytest.mark.parametrize("code", TRANSLATED)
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


# --- the choice of the language ------------------------------------------------------------------

def test_the_address_wins_over_the_browser_and_english_serves_the_others():
    for asked, browser, expected in (
            (None, None, "en"), (None, "en-GB", "en"), (None, "fr-CA", "fr"), (None, "ja", "ja"), (None, "fr_FR", "fr"),
            (None, "tr-TR", "en"), (None, "de-AT", "de"), (None, "es-419", "es"), (None, "it-CH", "it"),
            (None, "pt-BR", "pt-br"), (None, "pt-PT", "pt-br"), ("pt-BR", "de-DE", "pt-br"), (None, "zh-CN", "en"),
            ("ja", "fr-FR", "ja"), ("en", "fr-FR", "en"), ("FR", "ja-JP", "fr"),
            ("tr", "ja-JP", "ja"), ("", "ja-JP", "ja"), ("../fr", None, "en"), ("english", None, "en")):
        assert page.language(asked, browser) == expected, (asked, browser)
    assert start(locale="ja-JP").title[0].value == TEXTS["ja"]["title"]
    assert start("fr", "ja-JP").title[0].value == TEXTS["fr"]["title"]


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
    for name in ("page_content.py", "scan_view.py", "streamlit_app.py"):
        shutil.copy(APP / name, hosted / name)
    shutil.copytree(APP / "texts", hosted / "texts")
    for code in page.LANGUAGES:
        assert run_hosted(hosted, code).title[0].value == TEXTS[code]["title"]
    assert [sys.modules[name] for name in ("page_content", "scan_view")] == old, "the same modules, read again"


def test_a_text_changed_by_an_update_is_the_one_shown(hosted):
    """The texts are read at each run, so no earlier version of one stays in memory."""
    for name in ("page_content.py", "scan_view.py", "streamlit_app.py"):
        shutil.copy(APP / name, hosted / name)
    shutil.copytree(APP / "texts", hosted / "texts")
    assert run_hosted(hosted, "fr").title[0].value == TEXTS["fr"]["title"]
    file = hosted / "texts" / "fr.json"
    file.write_text(json.dumps({**TEXTS["fr"], "title": "Un titre neuf"}, ensure_ascii=False), encoding="utf-8")
    assert run_hosted(hosted, "fr").title[0].value == "Un titre neuf"
