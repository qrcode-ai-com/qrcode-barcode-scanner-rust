#!/usr/bin/env python3
"""Check the MIT source grant, the MIT AND Apache-2.0 AND ISC packages that hold the engine, and that
published or third-party artifacts are not relabelled."""
import importlib.util
import json
from pathlib import Path
import re
import tomllib
import unittest
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location('readme_build', ROOT / 'scripts/build-readme-actions.py')
readmes = importlib.util.module_from_spec(spec)
spec.loader.exec_module(readmes)
spec = importlib.util.spec_from_file_location('flutter_staging', ROOT / 'scripts/stage-flutter-package.py')
staging = importlib.util.module_from_spec(spec)
spec.loader.exec_module(staging)


def listed_readmes():
    """The committed list of maintained READMEs (scripts/maintained-readmes.txt)."""
    lines = (ROOT / 'scripts/maintained-readmes.txt').read_text().splitlines()
    return [line for line in lines if line and not line.startswith('#')]


def engine_license(version):
    """The license the engine release VERSION is published under."""
    parts = tuple(int(part) for part in version.split('.'))
    if parts > (0, 14, 2):
        return 'MIT AND Apache-2.0 AND ISC'
    if parts >= (0, 13):
        return 'MIT AND Apache-2.0'
    return 'MIT' if parts >= (0, 12) else 'AGPL-3.0-or-later'


class LicensingTests(unittest.TestCase):
    def test_owned_license_copies_are_standard_mit_with_requested_credits(self):
        license_text = (ROOT / 'LICENSE').read_text()
        self.assertTrue(license_text.startswith('MIT License\n'))
        for text in ('Thibaut Mélen & Nicolas Cella', 'QR Code AI', 'SuperNovae Studio',
                     'Permission is hereby granted, free of charge',
                     'The above copyright notice and this permission notice shall be included'):
            self.assertIn(text, license_text)
        paths = ['crates/qrcode-ai-gs1', 'crates/qrcode-ai-scanner', 'crates/qrcode-ai-scanner-cli',
                 'crates/qrcode-ai-scanner-node', 'crates/qrcode-ai-scanner-wasm',
                 'crates/qrcode-ai-scanner-py', 'integrations/mcp',
                 'integrations/openclaw', 'skills/qrcode-barcode-scanner', 'bindings/kotlin']
        for path in paths:
            with self.subTest(path=path):
                self.assertEqual((ROOT / path / 'LICENSE').read_bytes(), license_text.encode())

    def test_flutter_license_holds_the_mit_text_the_apache_text_and_the_isc_text(self):
        # pana, pub.dev's analyzer, reads only the package's root LICENSE: the Flutter package's holds
        # the MIT text, the Apache-2.0 text, then the ISC text, so pub.dev finds the three.
        # stage-flutter-package.py defines the form; its separator holds no word, so pana counts no
        # unclaimed token in it.
        mit = (ROOT / 'LICENSE').read_bytes()
        apache = (ROOT / 'crates/qrcode-ai-scanner/LICENSE-APACHE-2.0').read_bytes()
        isc = staging.isc_text((ROOT / 'crates/qrcode-ai-scanner/THIRD-PARTY.md').read_bytes())
        for words in (b'Copyright (C) 2010-2012 Daniel Beer', b'ISC License',
                      b'Permission to use, copy, modify, and/or distribute this software'):
            self.assertIn(words, isc)
        flutter = (ROOT / 'bindings/flutter/LICENSE').read_bytes()
        self.assertEqual(flutter, staging.flutter_license(mit, apache, isc))
        self.assertTrue(flutter.startswith(mit) and flutter.endswith(isc) and apache in flutter)
        # Each text ends its last line, so the separator makes one blank line between two.
        for text in (mit, apache, isc):
            self.assertTrue(text.endswith(b'\n') and not text.endswith(b'\n\n'))
        self.assertRegex(staging.FLUTTER_LICENSE_SEPARATOR, rb'\A\s*\Z')
        self.assertEqual((ROOT / 'bindings/flutter/LICENSE-APACHE-2.0').read_bytes(), apache)

    def test_aur_recipe_is_0bsd_like_the_published_aur_repository(self):
        # Arch recipes are 0BSD by convention; the packaged qrscan keeps its own license, which
        # the test of the pinned public binaries reads.
        # The owner chose 0BSD for this recipe on 23 November 2026, matching the AUR repository.
        recipe = (ROOT / 'distribution/aur/LICENSE').read_text()
        self.assertTrue(recipe.startswith('Copyright (C) 2026 SuperNovae\n'))
        self.assertIn('Permission to use, copy, modify, and/or distribute this software for any\n'
                      'purpose with or without fee is hereby granted.', recipe)
        self.assertNotIn('MIT License', recipe)
        pkgbuild = (ROOT / 'distribution/aur/PKGBUILD').read_text()
        self.assertIn('# SPDX-License-Identifier: 0BSD', pkgbuild)
        self.assertIn('The recipe is licensed under [0BSD](LICENSE).',
                      (ROOT / 'distribution/aur/README.md').read_text())

    def test_packages_that_hold_the_engine_declare_mit_apache_and_isc(self):
        # The engine holds the GS1 Barcode Syntax Dictionary and the rxing-derived reader code, both
        # Apache-2.0, and the QR code search derived from quirc, ISC: every package built from this
        # source that holds it declares the three.
        terms = 'MIT AND Apache-2.0 AND ISC'
        self.assertEqual(tomllib.loads((ROOT / 'Cargo.toml').read_text())['workspace']['package']['license'], terms)
        for path in ('bindings/flutter/rust', 'crates/qrcode-ai-scanner-py', 'crates/qrcode-ai-scanner-uniffi'):
            with self.subTest(path=path):
                self.assertEqual(tomllib.loads((ROOT / path / 'Cargo.toml').read_text())['package']['license'], terms)
        # The GS1 crate holds the dictionary and none of the reader code: MIT and Apache-2.0 alone.
        self.assertEqual(tomllib.loads((ROOT / 'crates/qrcode-ai-gs1/Cargo.toml').read_text())['package']['license'],
                         'MIT AND Apache-2.0')
        for path in ('crates/qrcode-ai-scanner', 'crates/qrcode-ai-scanner-cli',
                     'crates/qrcode-ai-scanner-node', 'crates/qrcode-ai-scanner-wasm'):
            with self.subTest(path=path):
                self.assertIs(tomllib.loads((ROOT / path / 'Cargo.toml').read_text())['package']['license']['workspace'],
                              True)
        self.assertEqual(json.loads((ROOT / 'crates/qrcode-ai-scanner-node/package.json').read_text())['license'], terms)
        self.assertIn(f'pkg.license = "{terms}";', (ROOT / 'scripts/patch-wasm-pkg.mjs').read_text())
        python = tomllib.loads((ROOT / 'crates/qrcode-ai-scanner-py/pyproject.toml').read_text())['project']
        self.assertEqual(python['license'], terms)
        self.assertEqual(python['license-files'], ['LICENSE', 'LICENSE-APACHE-2.0', 'NOTICE', 'THIRD-PARTY.md'])
        project = ET.parse(ROOT / 'bindings/dotnet/src/QRCodeAI.QRCodeBarcodeScanner/QRCodeAI.QRCodeBarcodeScanner.csproj')
        self.assertEqual(project.find('.//PackageLicenseExpression').text, terms)
        # RubyGems takes one SPDX identifier per entry: the three are listed, and the three apply.
        gemspec = (ROOT / 'bindings/ruby/qrcode-barcode-scanner.gemspec').read_text()
        self.assertIn('spec.licenses = %w[MIT Apache-2.0 ISC]', gemspec)
        self.assertNotIn("spec.license = 'MIT'", gemspec)
        # One POM entry holding the expression: several entries would read as a choice.
        gradle = (ROOT / 'bindings/kotlin/qrcodeaiscanner/build.gradle.kts').read_text()
        self.assertEqual(re.findall(r'name\.set\("([^"]*(?:MIT|Apache|AGPL)[^"]*)"\)', gradle), [terms])

    def test_wrappers_that_hold_no_engine_declare_mit(self):
        # These run qrscan or install a published engine; that engine keeps its own terms.
        self.assertEqual(tomllib.loads((ROOT / 'fuzz/Cargo.toml').read_text())['package']['license'], 'MIT')
        for path in ('integrations/mcp', 'integrations/openclaw', 'examples/web-vite', 'playground'):
            with self.subTest(path=path):
                self.assertEqual(json.loads((ROOT / path / 'package.json').read_text())['license'], 'MIT')
        self.assertEqual(json.loads((ROOT / 'bindings/php/composer.json').read_text())['license'], 'MIT')
        self.assertIn('badge/MIT-', (ROOT / 'README.md').read_text())
    def test_engine_packages_carry_the_apache_text_and_the_gs1_notice(self):
        # The Apache-2.0 text lives in the core (its rxing-derived code), the GS1 notice beside the
        # dictionary the GS1 crate vendors; the core holds no GS1 material and no notice.
        core, gs1 = ROOT / 'crates/qrcode-ai-scanner', ROOT / 'crates/qrcode-ai-gs1'
        sources = {'LICENSE-APACHE-2.0': core / 'LICENSE-APACHE-2.0',
                   'NOTICE': gs1 / 'third_party/gs1-syntax-dictionary/NOTICE'}
        self.assertIn('Apache License', sources['LICENSE-APACHE-2.0'].read_text())
        self.assertIn('GS1 Barcode Syntax Dictionary', sources['NOTICE'].read_text())
        self.assertIn('Apache License', (gs1 / 'third_party/gs1-syntax-dictionary/LICENSE').read_text())
        self.assertFalse((core / 'third_party').exists())
        for path in ('crates/qrcode-ai-gs1', 'crates/qrcode-ai-scanner-cli', 'crates/qrcode-ai-scanner-node',
                     'crates/qrcode-ai-scanner-py', 'bindings/flutter'):
            for name, source in sources.items():
                with self.subTest(path=path, name=name):
                    self.assertEqual((ROOT / path / name).read_bytes(), source.read_bytes())

    def test_engine_packages_carry_the_notices_of_the_derived_reader_code(self):
        # THIRD-PARTY.md, in the core, holds the notices of rxing, rqrr and quirc: the reader code
        # derives from them, so every package built from this source that holds the engine ships it.
        # package-inspect.py checks the archives; this reads what each one is told to pack.
        source = 'crates/qrcode-ai-scanner/THIRD-PARTY.md'
        notices = ' '.join((ROOT / source).read_text().split())
        for words in ('derive from rxing', 'derives from rqrr', 'Copyright 2019 Moritz Wanzenböck',
                      'a Rust port of quirc', 'Copyright (C) 2010-2012 Daniel Beer',
                      'Permission to use, copy, modify, and/or distribute this software'):
            self.assertIn(words, notices)
        for path in ('crates/qrcode-ai-scanner-cli', 'crates/qrcode-ai-scanner-node', 'crates/qrcode-ai-scanner-py'):
            with self.subTest(path=path):
                self.assertEqual((ROOT / path / 'THIRD-PARTY.md').read_bytes(), (ROOT / source).read_bytes())
        self.assertIn('THIRD-PARTY.md',
                      json.loads((ROOT / 'crates/qrcode-ai-scanner-node/package.json').read_text())['files'])
        # Each program or workflow that packs the engine from this source names the file it copies.
        for packer, words in (('scripts/add-npm-platform-notices.mjs', '"THIRD-PARTY.md"'),
                              ('scripts/patch-wasm-pkg.mjs', '"THIRD-PARTY.md"'),
                              ('scripts/cli-release.py', source), ('scripts/dotnet-package.py', source),
                              ('scripts/stage-swift-package.py', source),
                              ('bindings/dotnet/src/QRCodeAI.QRCodeBarcodeScanner/'
                               'QRCodeAI.QRCodeBarcodeScanner.csproj', source),
                              ('bindings/ruby/qrcode-barcode-scanner.gemspec', 'THIRD-PARTY.md'),
                              ('bindings/kotlin/qrcodeaiscanner/build.gradle.kts', source),
                              ('.github/workflows/mobile.yml', source),
                              ('.github/workflows/swift-package.yml', source)):
            with self.subTest(packer=packer):
                self.assertIn(words, (ROOT / packer).read_text())

    def test_swift_package_carries_the_apache_text_and_the_gs1_notice(self):
        # The xcframework holds the engine: the workflow copies the notices into it, pack refuses
        # it without them, the satellite takes the same files from the pinned engine commit, and
        # LICENSE-NOTES.md states the terms of the engine that satellite.json pins.
        pin = json.loads((ROOT / 'bindings/swift/package/satellite.json').read_text())
        stage = (ROOT / 'scripts/stage-swift-package.py').read_text()
        workflow = (ROOT / '.github/workflows/swift-package.yml').read_text()
        for name, path in (('LICENSE-APACHE-2.0', 'crates/qrcode-ai-scanner/LICENSE-APACHE-2.0'),
                           ('NOTICE', 'crates/qrcode-ai-gs1/third_party/gs1-syntax-dictionary/NOTICE'),
                           ('LICENSING.md', 'LICENSING.md')):
            with self.subTest(name=name):
                self.assertIn(f'"{name}": "{path}"', stage)
                self.assertIn(f' {path} ', workflow)
        self.assertIn(f"For engine {pin['engine']['tag'][1:]} this is `{engine_license(pin['engine']['tag'][1:])}`",
                      ' '.join((ROOT / 'bindings/swift/package/LICENSE-NOTES.md').read_text().split()))

    def test_flutter_guide_keeps_the_published_terms(self):
        flutter_guide = (ROOT / 'docs/api/flutter.mdx').read_text()
        self.assertNotIn('almost always needs', flutter_guide)
        self.assertIn('Published `qr_barcode_scanner` 0.11.0 retains', flutter_guide)

    def test_all_maintained_readmes_distinguish_source_and_archive_licenses(self):
        paths = readmes.maintained_readmes()
        self.assertEqual(sorted(str(path) for path in paths), listed_readmes(),
                         'add or remove the README in scripts/maintained-readmes.txt (sorted)')
        for path in paths:
            with self.subTest(path=path):
                text = (ROOT / path).read_text()
                self.assertEqual(text.count('<!-- qrscan-source-license:v1 -->'), 1)
                self.assertIn('MIT License', text)
                self.assertIn('Published archives retain', text)
                self.assertIn('third-party', text)
                self.assertNotRegex(text, r'(?i)(needs|requires|need) (?:the |a )?commercial licen[cs]e')

    def test_licensing_guide_links_work_from_a_flat_cli_archive(self):
        guide = (ROOT / 'LICENSING.md').read_text()
        targets = re.findall(r'\]\(([^)]+)\)', guide)
        self.assertGreaterEqual(len(targets), 6)
        for target in targets:
            with self.subTest(target=target):
                if target.startswith('https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/'):
                    self.assertTrue((ROOT / target.split('/blob/main/', 1)[1]).is_file())
                elif not target.startswith('https://'):
                    self.assertEqual(target, 'LICENSE', 'Only the adjacent LICENSE may be relative in the flat CLI archive')
        cli_readme = (ROOT / 'distribution/cli/README.md').read_text()
        self.assertNotIn('| `LICENSE` | the GNU Affero General Public License, version 3 |', cli_readme)
        self.assertIn('MIT in current source, AGPL-3.0-or-later in published 0.11.0 archives', cli_readme)

    def test_pinned_public_binaries_declare_the_license_of_the_version_they_pin(self):
        # Each Linux recipe wraps published CLI bytes, so it states the license of the release it
        # pins: AGPL-3.0-or-later up to 0.11.x, MIT from 0.12.0 to 0.12.3, MIT AND Apache-2.0 from
        # 0.13.0, whose engine holds the GS1 Barcode Syntax Dictionary (Apache-2.0): from then on the
        # archive holds the GS1 NOTICE and each recipe carries it. Later releases add ISC, for the QR
        # code search derived from quirc (engine_license). The pin is read from the recipe.
        def pinned(relative, pattern):
            found = re.search(pattern, (ROOT / relative).read_text(), re.M)
            self.assertIsNotNone(found, f'{relative} does not pin a version')
            return found[1]

        def carries_notice(relative, license, times=1):
            # The GS1 NOTICE goes with the Apache-2.0 material, from 0.13.0 on, and only then:
            # an older archive has no such member, and taking it would fail the build.
            found = len(re.findall(r'\bNOTICE\b', (ROOT / relative).read_text()))
            self.assertEqual(found, times if 'Apache-2.0' in license else 0, relative)
        license = engine_license(pinned('distribution/aur/PKGBUILD', r'^pkgver=(\S+)$'))
        self.assertIn(f"\nlicense=('{license}')\n", (ROOT / 'distribution/aur/PKGBUILD').read_text())
        carries_notice('distribution/aur/PKGBUILD', license)
        license = engine_license(pinned('distribution/aur/.SRCINFO', r'^\tpkgver = (\S+)$'))
        self.assertIn(f'\tlicense = {license}\n', (ROOT / 'distribution/aur/.SRCINFO').read_text())
        appdata = ET.parse(ROOT / 'distribution/appimage/qrcode-barcode-scanner.appdata.xml')
        license = engine_license(appdata.find('.//releases/release').get('version'))
        self.assertEqual(appdata.find('.//project_license').text, license)
        self.assertEqual(engine_license(pinned('distribution/appimage/build.sh', r'^version=(\S+)$')), license)
        carries_notice('distribution/appimage/build.sh', license)
        license = engine_license(pinned('distribution/rpm/qrcode-barcode-scanner.spec', r'^Version:\s+(\S+)$'))
        terms = pinned('distribution/rpm/qrcode-barcode-scanner.spec', r'^License:\s+(.+)$').split(' AND ')
        # The payload's third-party terms include MIT at every version, and ISC, which the list names
        # once; AGPL is only the scanner's.
        own = license.split(' AND ')
        self.assertEqual(terms[:len(own[:2])], own[:2])
        self.assertLessEqual(set(own), set(terms))
        self.assertEqual(len(terms), len(set(terms)), 'the spec names a license twice')
        carries_notice('distribution/rpm/qrcode-barcode-scanner.spec', license, times=2)
        self.assertEqual(terms.count('AGPL-3.0-or-later'), int(license == 'AGPL-3.0-or-later'))
        license = engine_license(pinned('distribution/debian/build.sh', r'^version=(\S+)$'))
        copyright = re.search(r"^cat >\"\$docdir/copyright\" <<'COPYRIGHT'\n(.*?)^COPYRIGHT$",
                              (ROOT / 'distribution/debian/build.sh').read_text(), re.M | re.S)[1]
        spelled = {'MIT': 'distributed under the MIT License.',
                   'MIT AND Apache-2.0': 'distributed under the MIT License and the Apache License 2.0',
                   'MIT AND Apache-2.0 AND ISC':
                       'distributed under the MIT License, the Apache License 2.0 and the ISC License',
                   'AGPL-3.0-or-later': 'distributed under AGPL-3.0-or-later'}
        for terms_of, phrase in spelled.items():
            (self.assertIn if terms_of == license else self.assertNotIn)(phrase, ' '.join(copyright.split()))
        # The copyright text names NOTICE once, and the list of files takes it once.
        carries_notice('distribution/debian/build.sh', license, times=2)
        self.assertIn('retain upstream third-party notices and licenses', ' '.join(copyright.split()))
        # The Termux recipe builds the source archive of the release it pins, a git archive of the
        # tagged tree, and installs license files of that tree.
        termux = 'distribution/termux/qrcode-barcode-scanner/build.sh'
        license = engine_license(pinned(termux, r'^TERMUX_PKG_VERSION="(\S+)"$'))
        # Termux spells a list of licences with commas.
        self.assertIn(f'\nTERMUX_PKG_LICENSE="{license.replace(" AND ", ", ")}"\n', (ROOT / termux).read_text())
        carries_notice(termux, license)
        files = re.search(r'^TERMUX_PKG_LICENSE_FILE="([^"]+)"$', (ROOT / termux).read_text(), re.M)[1]
        for name in files.split(', '):
            self.assertTrue((ROOT / name).is_file(), f'{termux} installs {name}, which the tree lacks')
        self.assertIn('GNU AFFERO GENERAL PUBLIC LICENSE', (ROOT / 'distribution/releases/historical-agpl-3.0.txt').read_text())

    def test_upstream_notices_are_kept_separate(self):
        self.assertIn('Apache License', (ROOT / 'crates/qrcode-ai-scanner/LICENSE-APACHE-2.0').read_text())
        for path in ('crates/qrcode-ai-scanner/src/engine/multi_reader.rs',
                     'crates/qrcode-ai-scanner/src/engine/databar_expanded.rs'):
            text = (ROOT / path).read_text()
            self.assertIn('Licensed under the Apache License, Version 2.0', text)
            self.assertIn('Copyright', text)
        self.assertIn('MPL-2.0', (ROOT / 'deny.toml').read_text())
        self.assertNotIn('"AGPL-3.0-or-later"', (ROOT / 'deny.toml').read_text())


if __name__ == '__main__':
    unittest.main()
