#!/usr/bin/env python3
"""The rules of check-site-links.py on small texts, each with one defect, then the table it reads."""
import importlib.util
import json
import pathlib
import re
import unittest
from urllib.parse import unquote

ROOT = pathlib.Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location("site_links", ROOT / "scripts/check-site-links.py")
links = importlib.util.module_from_spec(spec)
spec.loader.exec_module(links)

TABLE = json.loads((ROOT / "scripts/site-pages.json").read_text(encoding="utf-8"))
SITE = links.Site(TABLE)
EN, FR, JA = (TABLE["languages"][language] for language in ("en-US", "fr-FR", "ja-JP"))


def nine(addresses, without=()):
    return "\n".join(f"- [page]({address})" for key, address in addresses.items() if key not in without)


def problems(path, text, **others):
    files = {path: text, **others}

    return [message for _, message in links.check(SITE, list(files), files.__getitem__)]


class Address(unittest.TestCase):
    def test_a_page_of_the_table_passes_with_a_fragment_a_query_and_raw_letters(self):
        text = nine(EN) + f"\n[a]({EN['qr_create']}/wifi#how) [b]({EN['qr_app']}?ref=x) <{EN['home']}>."
        self.assertEqual(problems("README.md", text), [])
        raw = nine(FR).replace(FR["qr_create"], unquote(FR["qr_create"]))
        self.assertEqual(problems("a/README_fr_FR.md", raw), [])

    def test_an_address_without_a_language_or_outside_the_sitemap_is_refused(self):
        for address, why in {
            "https://qrcode-ai.com": "names no language",
            "https://qrcode-ai.com/": "names no language",
            "https://qrcode-ai.com/qr-code-scanner": "names no language",
            "https://qrcode-ai.com/en-US/qr-code-scanner/sdk/cobol": "is not a page",
            "https://qrcode-ai.com/fr-FR/qr-code-scanner": "is not a page",
        }.items():
            with self.subTest(address):
                found = problems("README.md", f"{nine(EN)}\n[x]({address}).")
                self.assertEqual(len(found), 1, found)
                self.assertTrue(found[0].startswith(f"address: {address} {why}"), found)

    def test_code_and_the_description_of_a_picture_are_not_links(self):
        sample = "https://qrcode-ai.com/barcode-scanner"
        for text in (f"It reads `{sample}`.", f"```json\n{{\"text\": \"{sample}\"}}\n```", f"<code>{sample}</code>",
                     f'<img src="a.png" alt="the link {sample} outlined">', f"![the link {sample}](a.png)"):
            with self.subTest(text):
                self.assertEqual(problems("README.md", f"{nine(EN)}\n\n{text}\n"), [])
        self.assertEqual(problems("page.html", f"<p>{nine(EN)}</p><pre>{sample}</pre>"), [])
        self.assertEqual(len(problems("README.md", f"{nine(EN)}\n\nOpen {sample}.\n")), 1)

    def test_a_mention_of_the_brand_another_host_and_an_email_are_not_links(self):
        text = "qrcode-ai.com, contact@qrcode-ai.com, https://pub.dev/publishers/qrcode-ai.com/packages, " \
               "https://github.com/qrcode-ai-com/x, https://qrcode-ai.com.example/x, qrcode-ai.com을"
        self.assertEqual(links.links_of(text), [])
        self.assertEqual(links.links_of("(qrcode-ai.com/en-US/pricing)"), ["https://qrcode-ai.com/en-US/pricing"])
        self.assertEqual(links.links_of("https://qrcode-ai.com/ja-JP。次"), ["https://qrcode-ai.com/ja-JP"])

    def test_the_file_of_a_package_registry_is_read_too(self):
        self.assertEqual(len(problems("package.json", '{"homepage": "https://qrcode-ai.com"}')), 1)
        self.assertEqual(problems("package.json", json.dumps({"homepage": EN["qr_scanner"]})), [])

    def test_a_test_and_a_tool_may_hold_any_address(self):
        for path in ("integrations/x/test/a.json", "fixtures/README.json", "scripts/a.json", "src/a.py"):
            self.assertEqual(problems(path, '"https://qrcode-ai.com/x"'), [])


class Language(unittest.TestCase):
    def test_a_link_to_another_language_is_refused(self):
        found = problems("README.md", f"{nine(EN)}\n[x]({FR['qr_scanner']})")
        self.assertEqual(found, [f"language: {FR['qr_scanner']} is in fr-FR, the text is for en-US"])
        found = problems("integrations/dify/readme/README_ja_JP.md", f"{nine(JA)}\n[x]({EN['qr_app']})")
        self.assertEqual(found, [f"language: {EN['qr_app']} is in en-US, the text is for ja-JP"])

    def test_a_page_in_english_only_may_be_linked_from_any_language(self):
        guide = f"{EN['qr_scanner']}/integrations/canva"
        self.assertEqual(problems("README_ja_JP.md", f"{nine(JA)}\n[x]({guide})"), [])
        self.assertEqual(problems("README_ja_JP.md", f"{nine(JA, ['qr_guides'])}\n[x]({guide})"), [])
        self.assertEqual(len(problems("README_ja_JP.md", f"{nine(JA)}\n[x]({EN['qr_scanner']}/cli)")), 1)

    def test_the_language_of_a_code(self):
        for code, served in {"de": {"de-DE"}, "pt_BR": {"pt-BR"}, "pt-br": {"pt-BR"}, "zh_Hans": {"zh-CN"}, "nb-NO": {"no-NO"},
                             "nn-NO": {"no-NO"}, "es-419": {"es-ES", "es-MX"}, "fr-FR": {"fr-FR"},
                             "am": {"en-US"}, "en_AU": {"en-GB", "en-IN", "en-SG", "en-US"}}.items():
            with self.subTest(code):
                self.assertEqual(SITE.serve(code), served)

    def test_the_folder_of_a_translated_documentation(self):
        self.assertEqual(problems("docs/python-site/limits.md", nine(EN)), [])
        self.assertEqual(problems("docs/python-site/fr/limits.md", nine(FR)), [])
        found = problems("docs/python-site/fr/limits.md", f"{nine(FR)}\n[x]({EN['qr_app']})")
        self.assertEqual(found, [f"language: {EN['qr_app']} is in en-US, the text is for fr-CA or fr-FR"])

    def test_the_keys_of_a_translations_file(self):
        def entry(addresses):
            return {"description": "\n".join(address.removeprefix("https://") for address in addresses.values())}
        path = "listing/firefox-translations.json"
        self.assertEqual(problems(path, json.dumps({"fr": entry(FR), "ja": entry(JA), "am": entry(EN)})), [])
        swapped = problems(path, json.dumps({"fr": entry(FR), "ja": {**entry(JA), "more": FR["home"]}}))
        self.assertEqual(swapped, [f"language [ja]: {FR['home']} is in fr-FR, the text is for ja-JP"])

    def test_the_languages_of_the_film_pages(self):
        path = "distribution/publisher/film-words.json"
        words = {code: {"links": {"read": [["x", address] for address in addresses.values()]}}
                 for code, addresses in {"en": EN, "fr": FR, "ja": JA}.items()}
        self.assertEqual(problems(path, json.dumps(words)), [])
        words["ja"]["links"]["learn"] = [["x", FR["home"]]]
        self.assertEqual(problems(path, json.dumps(words)),
                         [f"language [ja]: {FR['home']} is in fr-FR, the text is for ja-JP"])

    def test_a_link_of_a_film_has_an_address_for_each_language(self):
        path = "distribution/publisher/site.json"
        for french, wrong in {FR["qr_scanner"]: 0, JA["qr_scanner"]: 1}.items():
            urls = {"en": EN["qr_scanner"], "fr": french, "ja": JA["qr_scanner"]}
            film = {"links": {"docker run": {"url": urls["en"], "urls": urls}}}
            text = json.dumps({"pages": [], "films": {"docker": film}})
            with self.subTest(french):
                found = problems(path, text)
                self.assertEqual(len(found), wrong, found)
                self.assertTrue(all(message.startswith("language [fr]: ") for message in found), found)

    def test_the_regions_of_a_script(self):
        for path in links.BY_REGION:
            good = f'export const routes = {{\n  "fr-FR": {{\n    "A": "{FR["qr_scanner"]}"\n  }}\n}};\n'
            self.assertEqual(problems(path, good), [])
            self.assertEqual(len(problems(path, good.replace("fr-FR\": {", "de-DE\": {"))), 1)

    def test_the_texts_of_the_browser_demo_name_their_language(self):
        path = "examples/web-vite/texts/fr.json"
        self.assertEqual(problems(path, json.dumps({"links": FR})), [])
        self.assertEqual(problems(path, json.dumps({"links": FR, "answer": EN["qr_scanner"]})),
                         [f"language: {EN['qr_scanner']} is in en-US, the text is for fr-CA or fr-FR"])
        self.assertEqual(problems(path, json.dumps({"links": {**FR, "bc_app": ""}})),
                         ["complete: no link to the barcode scanner app"])

    def test_the_texts_of_the_streamlit_page(self):
        def texts(addresses, **more):
            return json.dumps({"links": nine(addresses), "samples": {"parcel": {"label": "x"}}, **more})
        folder = "examples/streamlit/texts/"
        PT = TABLE["languages"]["pt-BR"]
        for name, addresses in {"en": EN, "fr": FR, "ja": JA, "pt-BR": PT}.items():
            with self.subTest(name):
                self.assertEqual(problems(f"{folder}{name}.json", texts(addresses)), [])
                other = f"[x]({(JA if addresses is not JA else FR)['qr_app']})"
                found = problems(f"{folder}{name}.json", texts(addresses, note=other))
                self.assertEqual([message.split(":")[0] for message in found], ["language"])
        self.assertEqual(problems(f"{folder}fr.json", json.dumps({"links": nine(FR, ["bc_guides"])})),
                         ["complete: no link to a barcode guide"])

    def test_the_language_of_an_html_page(self):
        self.assertEqual(problems("a.html", f'<html lang="fr"><p>{nine(FR)}</p></html>'), [])
        self.assertTrue(problems("a.html", f'<html lang="en"><p>{nine(FR)}</p></html>'))
        path = "distribution/publisher/pages/guide.html"
        config = json.dumps({"pages": [{"source": "pages/guide.html", "lang": "fr"}]})
        others = {"distribution/publisher/site.json": config}
        self.assertEqual(problems(path, nine(FR, ["home"]), **others), [])

    def test_a_file_in_two_languages_holds_the_nine_pages_of_each(self):
        path = "integrations/canva/examples/packing-label/GALLERY.md"
        self.assertEqual(problems(path, nine(EN) + nine(FR)), [])
        self.assertEqual(problems(path, nine(EN) + nine(FR, ["qr_app"])),
                         ["complete [fr-FR]: no link to the QR code scanner app"])
        guide = f"{EN['qr_scanner']}/integrations/canva"  # in English only, so of the English text
        self.assertEqual(problems(path, f"{nine(EN)}\n{nine(FR, ['qr_guides'])}\n[x]({guide})"),
                         ["complete [fr-FR]: no link to a QR code guide"])
        self.assertEqual(problems(path, f"{nine(EN)}\n{nine(FR)}\n[x]({JA['home']})"),
                         [f"language [en-US]: {JA['home']} is in ja-JP, the text is for en-US or fr-FR"])


class Complete(unittest.TestCase):
    def test_each_of_the_nine_pages_is_asked(self):
        for key, name in links.NINE.items():
            with self.subTest(key):
                self.assertEqual(problems("README.md", nine(EN, [key])), [f"complete: no link to {name}"])

    def test_any_guide_counts_and_the_app_page_is_not_one(self):
        text = nine(EN, ["qr_guides"])
        self.assertEqual(problems("README.md", f"{text}\n[x]({EN['qr_scanner']}/sdk/rust)"), [])
        self.assertEqual(problems("README.md", f"{text}\n[x]({EN['qr_app']}/ios)"),
                         ["complete: no link to a QR code guide"])

    def test_a_text_in_a_language_without_a_page_of_the_site_is_not_asked(self):
        path = "integrations/browser-extension/listing/firefox-translations.json"
        self.assertEqual(problems(path, json.dumps({"am": {"description": "No link."}, "en_AU": {"x": nine(EN)}})), [])
        self.assertEqual(len(problems(path, json.dumps({"en_AU": {"x": "No link."}, "fr": {"x": "No link."}}))), 2)

    def test_a_page_of_its_own_kind_is_not_asked(self):
        for path in ("integrations/x/CHANGELOG.md", "plans/a.md", "spec/01-report.md", "SECURITY.md"):
            self.assertEqual(problems(path, "No link."), [])
        self.assertEqual(len(problems("integrations/x/NEW.md", "No link.")), 1)
        self.assertEqual(links.check(SITE, ["old/README.md"], lambda path: "No link.", ["old/**"]), [])

    def test_the_newest_container_page_is_read_although_its_folder_is_frozen(self):
        pages = ["distribution/docker/v0.9/README.md", "distribution/docker/v0.12/README.md"]
        found = links.check(SITE, pages, lambda path: "No link.", ["distribution/docker/v*"])
        self.assertEqual([path for path, _ in found], pages[1:])

    def test_a_shorter_page_names_exactly_what_it_leaves_out(self):
        path, (left_out, _) = "integrations/adobe-express/LISTING.md", links.SHORTER[
            "integrations/adobe-express/LISTING.md"]
        self.assertEqual(problems(path, nine(EN, left_out)), [])
        self.assertEqual(problems(path, nine(EN, left_out | {"bc_app"})),
                         ["complete: no link to the barcode scanner app"])
        self.assertEqual(len(problems(path, nine(EN, left_out - {"home"}))), 1)

    def test_the_text_to_paste_of_a_sheet_is_read(self):
        sheet = "integrations/x/LISTING.md"
        self.assertEqual(problems(sheet, f"```text\n{nine(EN)}\n```\n"), [])
        self.assertEqual(len(problems(sheet, f"```sh\n{nine(EN)}\n```\n")), 1)
        self.assertEqual(len(problems("README.md", f"```text\n{nine(EN)}\n```\n")), 1)

    def test_a_notebook_is_read_in_its_text_cells(self):
        def notebook(kind):
            return json.dumps({"cells": [{"cell_type": kind, "source": nine(EN).splitlines(True)}]})
        self.assertEqual(problems("a.ipynb", notebook("markdown")), [])
        self.assertEqual(len(problems("a.ipynb", notebook("code"))), 1)

    def test_the_name_of_a_notebook_gives_its_language(self):
        def notebook(text):
            return json.dumps({"cells": [{"cell_type": "markdown", "source": text.splitlines(True)}]})
        self.assertEqual(problems("examples/notebooks/scan-images.fr.ipynb", notebook(nine(FR))), [])
        found = problems("examples/notebooks/scan-images.fr.ipynb", notebook(f"{nine(FR)}\n[x]({EN['qr_app']})"))
        self.assertEqual(found, [f"language: {EN['qr_app']} is in en-US, the text is for fr-CA or fr-FR"])

    def test_the_same_problem_in_several_languages_is_printed_once(self):
        found = links.together([("a", "complete [de]: no link to x"), ("a", "complete [fr]: no link to x"),
                                ("a", "address: y")])
        self.assertEqual(found, {("a", "complete: no link to x"): ["de", "fr"], ("a", "address: y"): []})


class Demo(unittest.TestCase):
    BINDER = "https://mybinder.org/v2/gh/a/b/{}?urlpath=doc/tree/scan.ipynb"

    def test_a_translation_opens_the_demo_of_the_front_page(self):
        def page(addresses, tag):
            return f"{nine(addresses)}\n[Binder]({self.BINDER.format(tag)})"
        front = page(EN, "demos-v0.16.0")
        self.assertEqual(problems("docs/python-site/fr/index.md", page(FR, "demos-v0.16.0"), **{"README.md": front}), [])
        self.assertEqual(problems("docs/python-site/fr/index.md", page(FR, "demos-v0.15.0"), **{"README.md": front}),
                         ["demo: a link opens demos-v0.15.0, and README.md opens demos-v0.16.0"])
        # what a page shows as code opens nothing, and a tree without that link has nothing to compare
        shown = f"{nine(FR)}\n\n`{self.BINDER.format('demos-v0.15.0')}`"
        self.assertEqual(problems("docs/python-site/fr/index.md", shown, **{"README.md": front}), [])
        self.assertEqual(problems("docs/python-site/fr/index.md", page(FR, "demos-v0.15.0"), **{"README.md": nine(EN)}), [])


class Table(unittest.TestCase):
    def test_the_table_holds_nine_addresses_in_48_languages(self):
        self.assertEqual(TABLE["schema"], "qrcode-ai-site-pages/1")
        self.assertRegex(TABLE["read_on"], r"^\d{4}-\d\d-\d\d$")
        self.assertEqual(len(TABLE["languages"]), 48)
        for language, addresses in TABLE["languages"].items():
            with self.subTest(language):
                self.assertEqual(list(addresses), list(links.NINE))
                self.assertEqual(addresses["home"], f"https://qrcode-ai.com/{language}")
                self.assertEqual(len(set(addresses.values())), 9)
                for address in addresses.values():
                    self.assertTrue(address == addresses["home"] or address.startswith(addresses["home"] + "/"))
                    self.assertRegex(address, r"^[!-~]+$")
                for kind in ("qr", "bc"):
                    self.assertEqual(addresses[f"{kind}_app"], addresses[f"{kind}_scanner"] + "/app")
                    self.assertEqual(addresses[f"{kind}_guides"], addresses[f"{kind}_scanner"] + "/integrations")

    def test_no_address_stands_for_two_pages(self):
        listed = sum(len(addresses) for addresses in TABLE["languages"].values())
        under = TABLE["under_each_scanner"]
        extra = [path for path in under["in_every_language"] if path not in ("app", "integrations")]
        listed += 2 * (48 * len(extra) + len(under["in_english_only"]))
        listed += len(TABLE["english_pages_in_every_language"])
        listed += sum(len(other) for other in TABLE["their_address_in_another_language"].values())
        self.assertEqual(len(SITE.pages), listed)

    def test_the_guides_of_the_readmes_are_in_the_table(self):
        source = (ROOT / "scripts/readme_prose.py").read_text(encoding="utf-8")
        guides = set(re.findall(r"'((?:sdk|integrations)/[\w-]+|cli|docker|mcp|skills|sdk|integrations)'", source))
        self.assertGreater(len(guides), 20)
        for guide in guides:
            self.assertIn(f"{EN['qr_scanner']}/{guide}", SITE.pages)

    def test_every_entry_of_the_lists_names_a_file_of_this_tree(self):
        self.assertEqual(links.unused(links.tracked()), [])


if __name__ == "__main__":
    unittest.main()
