#!/usr/bin/env python3
"""Tests of scripts/check-public-samples.py. Python 3 standard library only."""
import importlib.util
import json
import pathlib
import unittest

HERE = pathlib.Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("samples", HERE / "check-public-samples.py")
samples = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(samples)

RAW = "https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/"
BARE = ("fixtures/symbology/mixed.png", "b1")


def run(texts, pictures=(), allowed=None):
    files = [BARE, *pictures, *((path, f"t{i}") for i, path in enumerate(texts))]
    return samples.problems(files, texts.__getitem__, allowed or {})


class Texts(unittest.TestCase):
    def test_an_address_of_a_test_picture_is_refused_at_any_revision(self):
        for revision in ("main", "a-tag", "0fe9f1c52ace"):
            found = run({"README.md": f"one\n[a sample]({RAW}{revision}/fixtures/symbology/mixed.png)"})
            self.assertEqual(len(found), 1)
            self.assertTrue(found[0].startswith("README.md:2 gives its reader a test picture"), found[0])

    def test_the_page_of_a_test_picture_on_github_is_refused(self):
        page = "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/fixtures/clean/a.jpg"
        self.assertEqual(len(run({"distribution/publisher/pages/support.html": f'<a href="{page}">x</a>'})), 1)

    def test_a_relative_link_and_an_image_are_refused(self):
        for text in ("[x](../../fixtures/symbology/mixed.png)", "![x](fixtures/clean/a.webp)",
                     '<img src="../fixtures/clean/a.png">', "curl -o a.png " + RAW + "main/fixtures/a/b.png"):
            self.assertEqual(len(run({"integrations/x/README.md": text})), 1, text)

    def test_a_sample_picture_is_accepted(self):
        self.assertEqual(run({"README.md": f"[the sample picture of a parcel]({RAW}main/docs/assets/scenes/parcel.jpg)"}), [])

    def test_a_command_of_a_checkout_and_the_folder_itself_are_accepted(self):
        self.assertEqual(run({"RELEASING.md": "qrscan fixtures/symbology/mixed.png\n[fixtures](fixtures/)"}), [])

    def test_the_tests_may_use_the_test_pictures(self):
        link = f"{RAW}main/fixtures/symbology/mixed.png"
        self.assertEqual(run({"integrations/x/test/scan.test.js": link, "tests/consumers/README.md": link,
                              "distribution/chocolatey/test.ps1": link}), [])

    def test_a_name_that_only_contains_test_is_read(self):
        self.assertEqual(len(run({"docs/latest/README.md": f"{RAW}main/fixtures/a/b.png"})), 1)


class Words(unittest.TestCase):
    SCENE = f"{RAW}main/docs/assets/scenes/parcel.jpg"

    def test_a_link_that_calls_our_picture_a_photo_is_refused_in_every_language(self):
        for says in ("photo of a parcel", "Photographs", "la photo du colis", "Testfotos", "foto del paquete", "снимката",
                     "фото посылки", "φωτογραφία", "zdjęcie paczki", "poza coletului", "siuntos nuotrauka", "荷物の写真",
                     "택배 사진", "包裹照片", "包裹相片", "צילום החבילה", "पार्सल की फ़ोटो", "fotoğraf", "பார்சல் புகைப்படம்",
                     "a csomag fényképe", "Felülről fényképezett csomag", "תצלום של חבילה", "світлина посилки", "ảnh chụp kiện hàng"):
            found = run({"integrations/x/README.md": f"one\n[{says}]({self.SCENE})"})
            self.assertEqual(len(found), 1, says)
            self.assertTrue(found[0].startswith("integrations/x/README.md:2 calls our picture a photo (1 in this file)"), found[0])

    def test_a_description_and_an_html_link_are_refused(self):
        for text in (f'<img src="{self.SCENE}" alt="A photo of a parcel">', f'<img alt="A photo of a parcel" src="{self.SCENE}">',
                     f"![five codes found in the photo](docs/assets/brand/five-codes-light.webp)",
                     '<a href="/fr/installer-lecteur-qr-code/#first-scan">photo du colis</a>',
                     r'"<img src=\"docs/assets/readme/objects/a.jpg\" alt=\"No code in this photo\">"'):
            self.assertEqual(len(run({"distribution/x/page.html": text})), 1, text)

    def test_the_photo_of_the_reader_is_accepted(self):
        for text in ("Take a sharper photo, then choose it.", "[scan a QR code from a photo](https://example.com/scan-qr-code-from-photo/)",
                     "docker run scanner /input/photo.jpg --pretty", f"Send a photo, or this [sample picture]({self.SCENE})."):
            self.assertEqual(run({"README.md": text}), [], text)

    def test_a_camera_a_screenshot_and_photoshop_are_not_photos(self):
        for says in ("Photoshop", "con la fotocamera", "Екранна снимка", "снимок экрана", "צילום מסך", "ảnh gói hàng", "fotogramma",
                     "fényképezőgép", "ảnh chụp màn hình"):
            self.assertEqual(run({"README.md": f"[{says}]({self.SCENE})"}), [], says)

    def test_a_description_that_says_our_picture_was_shot_is_refused(self):
        for says in ("Пазарна маса, снимана отгоре", "Toripöytä ylhäältä kuvattuna", "真上から撮った朝市のテーブル", "俯拍的集市摊位",
                     "從上方拍攝的市場攤位", "Yukarıdan çekilmiş bir pazar tezgâhı", "paket snimljen odozgo", "صندوق مصوَّر من الأعلى"):
            self.assertEqual(len(run({"README.md": f"![{says}]({self.SCENE})"})), 1, says)


class OwnTexts(unittest.TestCase):
    """The texts of the demos, of the notebooks and of the scenes: they name our pictures without a link."""
    NOTEBOOK = "examples/notebooks/texts/fr.md"

    def test_a_demo_that_calls_our_picture_a_photo_is_refused(self):
        for path, value, part in (
                ("examples/web-vite/texts/fr.json", {"pictures": {"parcel": {"name": "la photo du colis"}}}, "/pictures/parcel/name"),
                ("examples/web-vite/texts/ko.json", {"scanner": {"gallery": "스캔해 볼 사진"}}, "/scanner/gallery"),
                ("examples/streamlit/texts/hu.json", {"pick": "Válasszon egy fényképet."}, "/pick"),
                ("examples/streamlit/texts/pt-BR.json", {"found": {"one": "{count} código na foto {name}."}}, "/found/one"),
                ("docs/assets/scenes/fi/scenes.json", {"scenes": [{"alt": "Paketti ylhäältä kuvattuna"}]}, "/scenes/0/alt"),
                ("docs/assets/scenes/scenes.json", {"scenes": [{"alt": "A photo of a parcel"}]}, "/scenes/0/alt")):
            found = run({path: json.dumps(value, ensure_ascii=False)})
            self.assertEqual(len(found), 1, path)
            self.assertTrue(found[0].startswith(f"{path} {part} calls our picture a photo (1 in this file): "), found[0])

    def test_a_notebook_that_calls_our_picture_a_photo_is_refused(self):
        for text, part in (("<!-- words\nor = ou\nsize = Chaque photo d’essai fait 1500 pixels.\n-->\n", "/words/2"),
                           ("<!-- words\n-->\n<!-- cell: pick-title -->\n## 4. Choisir une autre photo\n", "/pick-title")):
            found = run({self.NOTEBOOK: text})
            self.assertEqual(len(found), 1, text)
            self.assertTrue(found[0].startswith(f"{self.NOTEBOOK} {part} calls our picture a photo"), found[0])

    def test_the_photo_of_the_reader_is_accepted_there(self):
        self.assertEqual(run({
            "examples/web-vite/texts/fr.json": json.dumps({
                "how": {"give": "Choisissez une photo"}, "questions": {"list": [{"answer": "Oui, dans une photo."}]},
                "script": {"next": {"closer": "Prenez la photo de plus près."}}, "pictures": {"parcel": {"name": "l’image du colis"}}}),
            "examples/streamlit/texts/fr.json": json.dumps({"nothing_help": "Comment reprendre la photo."}),
            self.NOTEBOOK: "<!-- words\n-->\n<!-- cell: scan-title -->\nPrenez `full` pour une photo.\n",
            "examples/other/texts/fr.json": json.dumps({"pick": "une photo"})}), [])

    def test_every_folder_of_these_texts_is_read(self):
        files = [path for path, _ in samples.tracked(HERE.parent)]
        self.assertEqual([sum(pattern.fullmatch(path) is not None for path in files) >= least
                          for (pattern, _), least in zip(samples.OWN_TEXTS, (39, 39, 6, 36))], [True] * len(samples.OWN_TEXTS))


class Pictures(unittest.TestCase):
    def test_a_copy_of_a_test_picture_in_a_demo_is_refused(self):
        self.assertEqual(run({}, [("examples/web/public/samples/label.png", "b1")]),
                         ["examples/web/public/samples/label.png is the test picture fixtures/symbology/mixed.png"])

    def test_a_copy_in_the_tests_and_another_picture_are_accepted(self):
        self.assertEqual(run({}, [("integrations/x/test/fixtures/label.png", "b1"), ("docs/assets/scenes/parcel.jpg", "b2")]), [])


class Exceptions(unittest.TestCase):
    def test_an_exception_hides_its_file_and_only_that_file(self):
        link = f"{RAW}main/fixtures/a/b.png"
        found = run({"a.md": link, "b.md": link}, allowed={"a.md": "why"})
        self.assertEqual([row.split(":")[0] for row in found], ["b.md"])

    def test_an_exception_that_is_no_longer_needed_is_refused(self):
        self.assertEqual(run({"a.md": "nothing"}, allowed={"a.md": "why"}),
                         ["ALLOWED names a.md, which has no such link any more"])


class Repository(unittest.TestCase):
    def test_the_program_reads_the_tracked_files_of_this_repository(self):
        files = dict(samples.tracked(HERE.parent))
        self.assertIn("fixtures/symbology/mixed-code128-qr.png", files)
        self.assertGreater(len(files), 1000)


if __name__ == "__main__":
    unittest.main()
