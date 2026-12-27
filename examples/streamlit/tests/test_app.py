"""The app through Streamlit's own test runner: each widget driven as a visitor would use it.

The scan, the uploads and the limits are tested on the English page. test_languages.py says what
every language must hold.
"""
import html
import io
import json
import os
import pathlib
import re

import pytest
import python_host_kit as kit
import qrcode_barcode_scanner
import tomllib
from PIL import Image
from streamlit.testing.v1 import AppTest

import page_content as page
import scan_view

APP = pathlib.Path(__file__).resolve().parents[1]
QR = "https://qrc-ai.com/76xMa"
CODE128 = "STOCK-4827"
PROFILES = ("fast", "frame", "full")
CUT_WARNING = "The time limit stopped the scan, so codes may be missing. Raise it in “Scan options”."
# The engine version requirements.txt pins; the host kit's default follows the other Python hosts.
ENGINE_VERSION = "0.15.0"
EN = page.texts("en")
LABELS = [EN["samples"][name]["label"] for name in scan_view.SAMPLES]
PICTURES = (page.BANNERS["en"]._replace(alt=EN["banner_alt"]), page.STEPS, page.RETURNS, page.FORMATS, page.RUNTIMES)
LINKS = [EN[key] for key in ("links_camera", "links_make", "links_more")]
# The QR Code AI pages every scanner destination links in its sentences: the home page, the two
# scanners, their apps, the four generator pages, the two guides of the route this app uses (Python)
# and the two lists of guides.
PAGES = {"https://qrcode-ai.com/en-US"} | {"https://qrcode-ai.com/en-US/" + path for path in (
    "qr-code-scanner", "barcode-scanner", "qr-code-scanner/app", "barcode-scanner/app",
    "qr-code-generator", "barcode-generator", "qr-code-generator/link", "barcode-generator/code-128",
    "qr-code-scanner/sdk/python", "barcode-scanner/sdk/python", "qr-code-scanner/integrations",
    "barcode-scanner/integrations")}


@pytest.fixture
def mixed_bytes():
    """The mixed fixture, or the copy an acceptance run staged, checked against its SHA-256."""
    return kit.mixed_bytes(APP)


def start():
    app = AppTest.from_file(str(APP / "streamlit_app.py"), default_timeout=120)
    app.run()
    assert not app.exception, app.exception
    return app


def upload(app, name, data, mime="image/png", budget=0):
    app.button(key="upload").click().run()
    app.number_input(key="budget-upload").set_value(budget)
    app.file_uploader(key="file").set_value((name, data, mime)).run()
    assert not app.exception, app.exception
    return app


def report_of(app):
    return json.loads(app.json[0].value)


def cards(app):
    """What the page shows for each code: (number and format, exact text), read from its cards."""
    found = [element.value for element in app.markdown if element.value.startswith(":violet-badge[")]
    texts = [element.value for element in app.code]
    return list(zip(found, texts, strict=False))


def rows(app):
    """The codes of the report, after a check that the page shows each one, numbered, with its exact text."""
    listed = scan_view.rows(report_of(app))
    assert cards(app) == [
        (f":violet-badge[{number}] **{' · '.join(scan_view.names(row, EN))}**", row["text"])
        for number, row in enumerate(listed, 1)]
    return listed


def images(app):
    """The address of every image on the page, in page order."""
    return [image.proto.imgs[0].url for image in app.get("image")]


def scan_images(app):
    """The images the scan drew: neither a thumbnail of a sample nor one of the README's pictures."""
    pictures = {item.light for item in PICTURES} | {item.dark for item in PICTURES}
    return [url for url in images(app)[len(scan_view.SAMPLES):] if url not in pictures]


def assert_about_section(app):
    """Below the scanner, on every view: the links in sentences, Ask AI and the pictures."""
    assert [header.value for header in app.subheader] == [
        "Scan with a camera, or make a code to test", "Ask AI", "How it works", "What it returns", "What it reads",
        "The same engine in other runtimes"]
    sentences = [element.value for element in app.markdown if element.value in LINKS]
    assert sentences == LINKS
    linked = re.findall(r"\]\((https://qrcode-ai\.com/[^)]+)\)", " ".join(sentences))
    assert sorted(linked) == sorted(PAGES) and all(sentence.endswith(".") for sentence in sentences)
    assert [element.value for element in app.markdown].count(page.ask_ai_badges(EN["prompt"])) == 1
    assert app.code[-1].value == EN["prompt"]
    # The banner, then the four pictures, all after the scan; light variants as the theme is unknown.
    shown = images(app)[-5:]
    assert shown == [item.light for item in PICTURES]
    assert all(url.startswith("https://raw.githubusercontent.com/qrcode-ai-com/") for url in shown)


def png(width, height, color="white"):
    buffer = io.BytesIO()
    Image.new("RGB", (width, height), color).save(buffer, format="PNG")
    return buffer.getvalue()


def test_the_first_visit_scans_the_sample_with_the_fast_profile():
    app = start()
    assert app.title[0].value == "Scan a QR code or barcode"
    # The scan is the first thing on the page: a phone shows both codes without scrolling.
    order = [element.type for element in app.main if element.type in ("title", "button", "success", "tab", "divider")]
    samples = len(scan_view.SAMPLES)
    assert order[:samples + 3] == ["title", *["button"] * (samples + 1), "success"], order
    assert_about_section(app)
    assert [button.label for button in app.button] == [*LABELS, "Upload an image"]
    assert app.session_state.source == "parcel" and app.selectbox(key="profile").value == "fast"
    assert app.number_input[0].value == 0
    assert app.success[0].value == "2 codes found in “Parcel”."
    assert rows(app) == [{"format": "qr_code", "text": QR, "kind": "url"},
                         {"format": "code128", "text": CODE128, "kind": "text"}]
    assert len(scan_images(app)) == 1
    # The app must never call the right result of its own sample incomplete.
    assert not app.warning and not report_of(app)["trace"]["budget_exhausted"]
    # Where the scan runs, said under the result: on Community Cloud, a Streamlit server.
    [note] = [caption.value for caption in app.caption if "Streamlit Community Cloud" in caption.value]
    assert ENGINE_VERSION in note and "a Streamlit server in the United States" in note
    [download] = app.get("download_button")
    assert download.label == "Download the report (JSON)"


@pytest.mark.parametrize("name", [name for name in scan_view.SAMPLES if name != "coffee-without-code"])
def test_each_sample_gives_the_codes_its_scene_declares(name):
    """scenes.json beside the pictures states what each one holds."""
    [scene] = [scene for scene in json.loads(scan_view.sample("scenes.json"))["scenes"] if scene["name"] == name]
    app = start()
    app.button(key=f"sample-{name}").click().run()
    assert not app.exception and not app.warning
    assert sorted((row["format"], row["text"]) for row in rows(app)) == sorted(
        (code["symbology"], code["text"]) for code in scene["codes"])
    count = len(scene["codes"])
    label = EN["samples"][name]["label"]
    assert app.success[0].value == f"{count} code{'' if count == 1 else 's'} found in “{label}”."
    assert len(scan_images(app)) == 1


def test_the_picture_without_a_code_says_so_and_links_the_guide():
    app = start()
    app.button(key="sample-coffee-without-code").click().run()
    assert not app.exception and not app.success and not rows(app)
    assert [warning.value for warning in app.warning] == ["No QR code or barcode found in this picture."]
    [help_text] = [element.value for element in app.markdown if element.value == EN["nothing_help"]]
    assert "/fix-a-code/code-not-scanning)" in help_text
    assert len(scan_images(app)) == 1


def test_decoded_fields_are_shown_as_plain_text():
    app = start()
    assert not app.text
    app.button(key="sample-skincare").click().run()
    assert [element.value for element in app.text] == ["Product number (GTIN): 09506000134352\nBatch: AB12"]


def test_a_wifi_code_gives_its_network_and_password():
    """No sample holds a Wi-Fi network: the card of the README pictures does."""
    card = scan_view.ASSETS / "readme" / "objects" / "wifi-card.jpg"
    [detection] = scan_view.scan(card.read_bytes(), "full", 0)["detections"]
    assert scan_view.fields(detection, EN) == [
        ("Network", "Cafe Guest"), ("Password", "flat-white-26"), ("Security", "WPA")]


def test_text_from_a_code_reaches_the_page_through_st_code_and_st_text_only():
    """A code that holds Markdown must put no link and no picture on the page."""
    hostile = "![x](https://example.com/x.png)"
    detection = {"symbology": "qr_code", "content": {"text": hostile},
                 "payload": {"kind": "wifi", "ssid": hostile, "password": hostile, "security": "WPA"}}
    [row] = scan_view.rows({"detections": [detection]})
    assert hostile not in " ".join(scan_view.names(row, EN))
    assert ("Network", hostile) in scan_view.fields(detection, EN)
    source = (APP / "streamlit_app.py").read_text()
    body = source[source.index("def code_cards"):source.index("def python_code")]
    assert re.findall(r"st\.(\w+)\([^)]*(?:\[\"text\"\]|value)", body) == ["code", "text"]


def test_the_marked_image_still_holds_its_codes():
    """The marks lie on the picture, outside the codes: a scan of the marked image reads them again."""
    for item in scan_view.SAMPLES.values():
        data = scan_view.sample(item.file, item.folder)
        report = scan_view.scan(data, "full", 0)
        again = scan_view.scan(scan_view.marked(data, report), "full", 0)
        texts = [sorted(row["text"] for row in scan_view.rows(one)) for one in (report, again)]
        assert texts[0] == texts[1], item.name


def test_a_small_image_gets_a_white_border_for_its_numbers_only():
    item = scan_view.SAMPLES["coffee-without-code"]
    data = scan_view.sample(item.file, item.folder)
    report = scan_view.scan(data, "fast", 0)
    assert not report["detections"]
    sizes = [Image.open(io.BytesIO(one)).size for one in (data, scan_view.marked(data, report))]
    assert sizes[0] == sizes[1]


def test_the_python_code_is_the_scan_the_page_made(tmp_path, monkeypatch, capsys):
    app = start()
    [code] = [element.value for element in app.code if element.value.startswith("import ")]
    (tmp_path / "parcel.jpg").write_bytes(scan_view.sample("parcel.jpg"))
    monkeypatch.chdir(tmp_path)
    exec(compile(code, "shown", "exec"), {})  # noqa: S102 - the page's own text
    assert capsys.readouterr().out == f"qr_code {QR}\ncode128 {CODE128}\n"


def test_a_samples_only_page_takes_no_upload(monkeypatch):
    """The mode for a host whose terms exclude the images of visitors: one environment variable."""
    monkeypatch.setenv("QRSCAN_SAMPLE_ONLY", "1")
    app = start()
    assert [button.label for button in app.button] == LABELS and not app.file_uploader
    assert [row["text"] for row in rows(app)] == [QR, CODE128]
    [sentence] = [element.value for element in app.markdown if element.value.startswith("This page scans its samples")]
    assert "https://qrcode-ai.com/en-US/qr-code-scanner)" in sentence
    assert_about_section(app)


@pytest.mark.parametrize("profile", PROFILES)
def test_an_uploaded_mixed_image_gives_both_codes_in_each_profile(mixed_bytes, profile):
    app = start()
    app.selectbox(key="profile").set_value(profile)
    upload(app, "label.png", mixed_bytes)
    assert app.success[0].value == "2 codes found in label.png."
    assert [row["text"] for row in rows(app)] == [QR, CODE128]
    report = kit.assert_mixed(json.loads(app.json[0].value), profile, ENGINE_VERSION)
    direct = qrcode_barcode_scanner.scan(mixed_bytes, profile, budget_ms=0)
    assert report["detections"] == json.loads(json.dumps(direct["detections"]))


def test_the_upload_view_waits_for_a_file_and_names_the_limit():
    app = start()
    app.button(key="upload").click().run()
    [uploader] = app.file_uploader
    assert uploader.allowed_type == [".png", ".jpg", ".jpeg", ".webp", ".gif"]
    assert app.info[0].value == "Choose an image to scan." and not app.success and not cards(app)
    assert app.number_input[0].value == scan_view.UPLOAD_BUDGET_MS == 10_000
    # The section below the scanner is there before any file is chosen.
    assert_about_section(app)


def test_an_image_without_code_and_a_file_that_is_no_image(tmp_path):
    app = upload(start(), "blank.png", png(64, 48))
    assert app.warning[0].value == "No QR code or barcode found in this picture." and not app.success
    app = upload(start(), "notes.png", b"this is not an image")
    assert app.error[0].value == f"{EN['error_no_image']} [QRS-001]" and not scan_images(app)
    assert_about_section(app)


def test_an_oversized_image_is_refused_before_the_scan():
    app = upload(start(), "wide.png", png(5000, 8))
    assert app.error[0].value == ("This image is too large. The app reads up to 4,096 pixels a side and 16 million "
                                  "pixels in all. [QRS-002]")


def test_a_scan_that_was_cut_says_so(mixed_bytes):
    app = start()
    app.selectbox(key="profile").set_value("full")
    app = upload(app, "mixed.png", mixed_bytes, budget=1)
    report = json.loads(app.json[0].value)
    shown = any(warning.value == CUT_WARNING for warning in app.warning)
    assert shown is report["trace"]["budget_exhausted"]


def test_the_pictures_prompt_and_ask_ai_links_match_the_readme():
    """The README beside the app passes the destination's checks; the page shows the same pictures and links."""
    readme = (APP / "README.md").read_text()
    for item in PICTURES:
        assert item.light in readme and item.dark in readme, item.alt
        assert f'alt="{html.escape(item.alt, quote=False)}"' in readme, item.alt
        assert (item.url(False), item.url(True)) == (item.light, item.dark)
    start, end = "<!-- qrcode-ai-readme-actions:v2 -->", "<!-- /qrcode-ai-readme-actions:v2 -->"
    # The block opens with the film of the package. The assistants are under their own title.
    block = readme[readme.index("### Ask AI", readme.index(start)):readme.index(end)]
    assert re.search(r"```text\n(.*?)\n```", block, re.S)[1] == EN["prompt"]
    badges = re.findall(r"\[!\[([^\]]+)\]\((https://[^)]+)\)\]\((https://[^)]+)\)", block)
    links = page.ask_ai_links(EN["prompt"])
    assert [(label, url) for label, _, url in badges] == [(label, url) for _, label, url in links]
    assert [badge for _, badge, _ in badges] == re.findall(
        r"\]\((https://[^)]+\.svg)\)", page.ask_ai_badges(EN["prompt"]))
    # Four assistants open with the prompt in their address, the other five open their home page.
    prefilled = [label for _, label, url in links if "?q=" in url]
    assert prefilled == ["ChatGPT", "Claude", "Grok", "Perplexity"]


def test_the_requirements_pin_the_published_engine():
    assert (APP / "requirements.txt").read_text().split() == [
        "streamlit==1.67.0", "pillow==13.0.0", f"qrcode-barcode-scanner=={qrcode_barcode_scanner.__version__}"]
    assert qrcode_barcode_scanner.__version__ == ENGINE_VERSION


def test_the_config_beside_the_app_matches_its_limits():
    """Community Cloud reads .streamlit/config.toml beside the entrypoint; it must hold the app's limit."""
    config = tomllib.loads((APP / ".streamlit" / "config.toml").read_text())
    theme = config.pop("theme")
    assert config == {"server": {"maxUploadSize": 8}, "browser": {"gatherUsageStats": False}}
    assert set(theme["light"]) == set(theme["dark"]), "a light and a dark theme with the same colours named"
    assert config["server"]["maxUploadSize"] * 1024 * 1024 == scan_view.MAX_BYTES
    assert not (APP.parents[1] / ".streamlit").exists(), "a root config would be read by every app"


def test_the_acceptance_reports_are_written_through_the_app(mixed_bytes):
    """Three reports for scripts/destination-acceptance.py, when an acceptance run asks for them."""
    if not os.environ.get(kit.REPORTS_VARIABLE):
        pytest.skip(f"{kit.REPORTS_VARIABLE} is not set")

    def scan(profile):
        app = start()
        app.selectbox(key="profile").set_value(profile)
        upload(app, "mixed.png", mixed_bytes)
        assert app.success[0].value == "2 codes found in mixed.png."
        return kit.assert_mixed(json.loads(app.json[0].value), profile, ENGINE_VERSION)

    assert len(kit.write_acceptance_reports(scan)) == 3
