#!/usr/bin/env python3
"""Tests of scripts/check-public-samples.py. Python 3 standard library only."""
import importlib.util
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

    def test_a_photographed_scene_is_accepted(self):
        self.assertEqual(run({"README.md": f"[the photo of a parcel]({RAW}main/docs/assets/scenes/parcel.jpg)"}), [])

    def test_a_command_of_a_checkout_and_the_folder_itself_are_accepted(self):
        self.assertEqual(run({"RELEASING.md": "qrscan fixtures/symbology/mixed.png\n[fixtures](fixtures/)"}), [])

    def test_the_tests_may_use_the_test_pictures(self):
        link = f"{RAW}main/fixtures/symbology/mixed.png"
        self.assertEqual(run({"integrations/x/test/scan.test.js": link, "tests/consumers/README.md": link,
                              "distribution/chocolatey/test.ps1": link}), [])

    def test_a_name_that_only_contains_test_is_read(self):
        self.assertEqual(len(run({"docs/latest/README.md": f"{RAW}main/fixtures/a/b.png"})), 1)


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
