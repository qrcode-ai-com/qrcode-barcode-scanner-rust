#!/usr/bin/env python3
"""Exercise URL payloads, README preservation and publication boundaries."""
import base64
import hashlib
import importlib.util
import json
from pathlib import Path
import re
import subprocess
import unittest
from urllib.parse import parse_qs, urlsplit, unquote
import readme_films
from readme_prose import GUIDES, canonical_links, prose_links
from readme_actions import (ASSETS, END, START, action_block, action_position, ai_links, file_access, html_tags,
                            insert_actions, mcp_links, question, strip_actions)
from readme_licensing import START as LICENSE_START, with_license

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location('builder', ROOT / 'scripts/build-readme-actions.py')
builder = importlib.util.module_from_spec(spec)
spec.loader.exec_module(builder)
# Glama's score badge, as Glama gives it. On GitHub it links back to the listing; Glama drops the
# link around it and shows the image alone. It is not one of the five pictures.
GLAMA_LISTING = 'https://glama.ai/mcp/servers/qrcode-ai-com/qrcode-barcode-scanner-mcp'
GLAMA_BADGE = f'[![qrcode-ai-com/qrcode-barcode-scanner-mcp MCP server]({GLAMA_LISTING}/badges/score.svg)]({GLAMA_LISTING})'


# The QR Code AI pages that every package page links in a sentence, beside its two guides.
TARGETS = ('qr-code-scanner', 'barcode-scanner', 'qr-code-generator', 'qr-code-generator/link',
           'barcode-generator', 'barcode-generator/code-128', 'qr-code-scanner/app', 'barcode-scanner/app')
# The pages a package registry or a package directory shows, and the guide of each.
PACKAGE_PAGES = {
    'README.md': 'sdk',
    'crates/qrcode-ai-scanner/README.md': 'sdk/rust',
    'crates/qrcode-ai-scanner-cli/README.md': 'cli',
    'crates/qrcode-ai-gs1/README.md': 'sdk/rust',
    'crates/qrcode-ai-scanner-node/README.md': 'sdk/nodejs',
    'crates/qrcode-ai-scanner-wasm/README.md': 'sdk/javascript',
    'crates/qrcode-ai-scanner-py/README.md': 'sdk/python',
    'distribution/npm/README.md': 'sdk/nodejs',
    'bindings/dotnet/README.md': 'sdk/dotnet',
    'bindings/flutter/README.md': 'sdk/flutter',
    'bindings/go/README.md': 'sdk/go',
    'bindings/kotlin/README.md': 'sdk/android',
    'bindings/php/README.md': 'sdk/php',
    'bindings/ruby/README.md': 'sdk/ruby',
    'bindings/swift/README.md': 'sdk/ios',
    'bindings/swift/package/README.md': 'sdk/ios',
}


def listed_readmes():
    """The committed list of maintained READMEs (scripts/maintained-readmes.txt)."""
    lines = (ROOT / 'scripts/maintained-readmes.txt').read_text().splitlines()
    return [line for line in lines if line and not line.startswith('#')]


class ReadmeActions(unittest.TestCase):
    def test_prefill_routes_keep_exact_text_and_paste_routes_use_only_official_homepages(self):
        prompt = question('Flutter & café', 'https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/bindings/flutter/README.md')
        expected = [('chatgpt.com', '/', 'q'), ('claude.ai', '/new', 'q'),
                    ('gemini.google.com', '/', None), ('grok.com', '/', 'q'), ('www.perplexity.ai', '/', 'q'),
                    ('copilot.com', '/', None), ('chat.deepseek.com', '/', None),
                    ('www.meta.ai', '/', None), ('qwen.ai', '/', None)]
        self.assertEqual(len(ai_links(prompt)), 9)
        for (_, _, link), (host, path, param) in zip(ai_links(prompt), expected, strict=True):
            parsed = urlsplit(link)
            self.assertEqual((parsed.scheme, parsed.netloc, parsed.path), ('https', host, path))
            self.assertEqual(parse_qs(parsed.query), {param: [prompt]} if param else {})
            self.assertEqual(parsed.fragment, '')
        self.assertIn('if a page is unavailable', prompt)
        self.assertIn('Do not invent', prompt)
        contextual = question('MCP', 'https://qrcode-ai.com/', context='Local stdio adapter for the scanner.')
        self.assertIn('Provided README context (verify against the sources): Local stdio adapter for the scanner.', contextual)

    def test_editor_configuration_is_exact_pinned_and_has_no_grants(self):
        config = json.loads((ROOT / 'distribution/readme-actions.json').read_text())['mcpLaunch']
        cursor, vscode = mcp_links(config)
        self.assertEqual(json.loads(base64.b64decode(parse_qs(urlsplit(cursor[2]).query)['config'][0])), config)
        native = parse_qs(urlsplit(vscode[2]).query)['url'][0]
        self.assertEqual(json.loads(unquote(native.split('?', 1)[1])), {'name': 'qrscan', **config})
        with self.assertRaises(ValueError):
            mcp_links({**config, 'env': {'ALLOWED_ROOTS': '/'}})
        with self.assertRaises(ValueError):
            mcp_links({'command': 'npx', 'args': ['--yes', '--ignore-scripts', '@qrcode-ai-com/qrcode-barcode-scanner-mcp@latest']})

    def test_install_buttons_name_their_version_and_what_it_reads(self):
        launch = builder.launches()
        reviewed = json.loads((ROOT / 'distribution/readme-actions.json').read_text())['mcpLaunch']
        packed = json.loads((ROOT / 'integrations/mcp/package.json').read_text())
        self.assertEqual(launch['README.md'], reviewed)
        self.assertEqual(launch['integrations/mcp/README.md']['args'][2], f"{packed['name']}@{packed['version']}")
        for version in ('0.2.1', '0.3.7'):
            self.assertIn('reads no file until you name a folder', file_access(version))
        for version in ('0.4.0', '0.10.0', '1.0.0'):
            self.assertIn('can read the pictures of the project open in your editor', file_access(version))
        outputs = builder.outputs()
        for path, config in launch.items():
            block = outputs[path].split(START)[1].split(END)[0]
            for _, _, url in mcp_links(config):
                self.assertIn(url, block, path)
            self.assertIn(file_access(config['args'][2].rsplit('@', 1)[1]), block, path)

    def test_generated_blocks_preserve_the_original_body_and_are_idempotent(self):
        original = '# Flutter\n\nNatural description.\n\n```dart\nscan(bytes);\n```\n'
        block = action_block('Explain this destination.')
        rendered = insert_actions(original, block)
        self.assertEqual(strip_actions(rendered), original)
        self.assertEqual(insert_actions(rendered, block), rendered)
        with self.assertRaises(ValueError):
            strip_actions(rendered + block)
        self.assertIn('Copy the plain-text prompt', block)
        self.assertIn('```text\nExplain this destination.\n```', block)
        self.assertNotIn('Google AI Studio', block)
        self.assertIn('](https://gemini.google.com/)', block)

    def test_the_block_comes_after_the_description_the_installation_and_the_first_example(self):
        block = action_block('What does it do?')
        steps = ('## Install\n\n```sh\nnpm install scanner\n```\n\n', '## What it needs\n\nNode.js 18.\n\n',
                 '## Scan an image\n\n```js\nscan(bytes);\n```\n\n', '## What it returns\n\nA report.\n')
        page = '# Scanner\n\nReads QR codes and barcodes.\n\n' + ''.join(steps)
        cases = {
            'after the example that follows the installation': (page, '## What it returns'),
            'after the installation that follows the example':
                ('# Scanner\n\nReads codes.\n\n' + steps[2] + steps[0] + steps[3], '## What it returns'),
            'after a quick start, which installs and shows':
                ('# Scanner\n\nReads codes.\n\n## Quick start\n\n```sh\nscan a.png\n```\n\n' + ''.join(steps), '## Install'),
            'a heading inside a code block does not count':
                (page.replace('scan(bytes);', '## Not a heading\nscan(bytes);'), '## What it returns'),
            'a heading inside a folded part does not count':
                (page.replace('## What it returns', '<details>\n\n## Folded\n\n</details>\n\n## What it returns'), '## What it returns'),
            'a comment stays with the heading below it':
                (page.replace('## What it returns', '<!-- kept -->\n## What it returns'), '<!-- kept -->\n## What it returns'),
            'a page without those headings: after its second code block':
                ('# A\n\nText.\n\n## One\n\n```sh\na\n```\n\n## Two\n\n```sh\nb\n```\n\n## Three\n\nEnd.\n', '## Three'),
        }
        for name, (text, following) in cases.items():
            with self.subTest(name):
                rendered = insert_actions(text, block)
                before, after = rendered.split(START)[0], rendered.split(END + '\n\n')[1]
                self.assertTrue(after.startswith(following), after[:60])
                self.assertEqual(before + after, text)
                self.assertEqual(insert_actions(rendered, block), rendered)
        # It never enters the source-license section, which always ends the page.
        for text in ('# A\n\nText.\n', '# A\n\nText.\n\n## Use\n\n```sh\na\n```\n'):
            licensed = with_license(text)
            rendered = insert_actions(licensed, block)
            self.assertLess(rendered.index(END), rendered.index(LICENSE_START))
            self.assertEqual(strip_actions(rendered), licensed)
            self.assertEqual(with_license(rendered), rendered)

    def test_every_page_opens_with_its_own_text(self):
        """The first thing under a title is the description, never the Ask AI block, and a package page
        shows its installation and its first example before the block."""
        for path, text in builder.outputs().items():
            if not path.endswith('.md') or path.startswith('docs/readme/') or path in builder.PLAIN_PAGES:  # no such block
                continue
            with self.subTest(path=path):
                clean = strip_actions(text)
                title = re.search(r'^# .+\n\n', text, re.M)
                self.assertGreater(text.index(START) - title.end(), 60)
                self.assertEqual(text.index(START), action_position(clean))
                if path in PACKAGE_PAGES:
                    self.assertGreaterEqual(text[:text.index(START)].count('```'), 4)

    def test_the_prompt_asks_a_question_of_that_page(self):
        config = json.loads((ROOT / 'distribution/readme-actions.json').read_text())
        documents = [*builder.maintained_readmes(), *builder.LISTINGS, *builder.FOLDED_LISTINGS]
        notebooks = [path for path in builder.NOTEBOOKS if path in config['readers']]
        self.assertEqual(sorted(config['readers']), sorted([*documents, *notebooks]), 'one question for each maintained document')
        asks = [config['readers'][path]['ask'] for path in documents]
        self.assertEqual(len(asks), len(set(asks)), 'two documents ask the same question')
        for path in documents:
            text = (ROOT / path).read_text()
            prompt = builder.prompt_of(path, text)
            with self.subTest(path=path):
                self.assertTrue(prompt.startswith(config['readers'][path]['ask'] + ' '))
                self.assertNotIn('publication is not implied', prompt)
                self.assertNotIn('publication is not implied', text)
                for page in config['readers'][path].get('pages', ()):
                    self.assertRegex(page, r'^https://[^ ]+$')
        with self.assertRaises(ValueError):
            question('Scanner', 'https://qrcode-ai.com/', ask='Tell me about it.')

    def test_a_context_that_introduces_an_example_ends_with_a_period(self):
        prompt = question('Scanner', 'https://qrcode-ai.com/', context='Use one of these packages: import that one:')
        self.assertIn('Use one of these packages: import that one. Read the public pages below first', prompt)
        kept = question('Scanner', 'https://qrcode-ai.com/', context='It reads codes. Offline.')
        self.assertIn('It reads codes. Offline. Read the public pages below first', kept)
        for path in builder.maintained_readmes():
            with self.subTest(path=path):
                self.assertNotIn(': Read the public pages', builder.prompt_of(path, (ROOT / path).read_text()))

    def test_package_pages_carry_the_ten_targets_and_every_format(self):
        """What a registry shows of a package: each QR Code AI page in a sentence, each code family."""
        for path, page in PACKAGE_PAGES.items():
            text = (ROOT / path).read_text()
            with self.subTest(path=path):
                linked = {url.removeprefix('https://qrcode-ai.com/en-US/') for url in prose_links(text)}
                guides = {f'qr-code-scanner/{page}', f'barcode-scanner/{page}'}
                self.assertEqual(sorted(({*TARGETS} | guides) - linked), [])
                # The GS1 crate reads the text of a code, not an image: it lists no code family.
                for name in () if 'gs1' in path else ('Data Matrix', 'PDF417', 'EAN-13', 'UPC-A', 'Code 128', 'GS1 DataBar Limited'):
                    self.assertIn(name, text)
                self.assertRegex(text.split('```')[0], r'QR codes? and barcodes?|GS1')
        # npm cuts a README after 65,536 characters.
        for path in ('crates/qrcode-ai-scanner-node/README.md', 'crates/qrcode-ai-scanner-wasm/README.md',
                     'distribution/npm/README.md', 'integrations/mcp/README.md'):
            self.assertLess(len((ROOT / path).read_text()), 60_000, path)

    def test_a_scan_with_its_output_stands_before_ask_ai(self):
        """What a store shows first: the command and the exact lines it prints, then Ask AI.

        The lines are the two values of the sample label, or the five of the market photo.
        """
        samples = (('https://qrc-ai.com/76xMa', 'STOCK-4827'),
                   ('https://qrcode-ai.com', 'CRATE-07', 'PAID 14.50', '2400612002405', '48120612'))
        shown = [path for path in PACKAGE_PAGES if 'gs1' not in path]
        for path in (*shown, 'distribution/artifacthub/LISTING.md', 'distribution/jsr/PAGE.md',
                     'integrations/github-action/README.md'):
            with self.subTest(path=path):
                first = (ROOT / path).read_text().split(START)[0]
                self.assertIn('```', first)
                printed = '\n'.join(re.findall(r'```text\n(.+?)```', first, re.S)) or first
                self.assertTrue(any(all(value in printed for value in values) for values in samples),
                                'no output of a known sample before Ask AI')

    def test_a_film_has_a_light_poster_and_two_links(self):
        """The poster is a 1280x720 JPEG of at most 250 KB with its present mark, and the page names the film
        in a sentence too, for a registry that drops the link around a picture."""
        self.assertEqual(readme_films.film_of('bindings/python/README.md'), '')
        for name, film in readme_films.RECORD.items():  # a page that a film does not name would lose its sentence
            self.assertLessEqual(set(film.get('sentences', {})), set(film['pages']), name)
        self.assertNotIn('Snap instead', readme_films.film_of('bindings/go/README.md'))
        self.assertIn('installed with Snap instead of Nix', readme_films.film_of('distribution/nix/README.md'))
        for path, (sentence, film, name, words) in readme_films.FILMS.items():
            with self.subTest(path=path):
                poster = (ROOT / readme_films.POSTERS / name).read_bytes()
                self.assertLessEqual(len(poster), 250_000)
                frame = re.search(rb'\xff[\xc0\xc2]..\x08(..)(..)', poster, re.S)
                self.assertEqual([int.from_bytes(side, 'big') for side in frame.groups()], [720, 1280])
                text = (ROOT / path).read_text()
                if path in builder.NOTEBOOKS:
                    text = ''.join(json.loads(text)['cells'][0]['source'])
                block = text if path in builder.PLAIN_PAGES else text[text.index(START):text.index(END)]
                self.assertIn(f'{sentence}: [watch it on YouTube]({film}), with captions in 40 languages.', block)
                if path in builder.TEXT_LINKS:  # its page drops the link around a picture
                    self.assertNotIn(readme_films.POSTERS, block)
                    continue
                mark = hashlib.sha256(poster).hexdigest()[:12]
                source = f'{readme_films.RAW}{readme_films.POSTERS}{name}?v={mark}'
                self.assertIn(f'<a href="{film}"><img src="{source}" width="640" alt="{words}"></a>' if path in builder.NOTEBOOKS
                              else f'[![{words}]({source})]({film})', block)

    def test_a_page_without_a_block_holds_its_film_once(self):
        """The Wasmer page has no "Ask AI" block and no comment: its film ends the section of its first example. In the
        skill, the film comes after everything an agent has to do."""
        for path in builder.PLAIN_PAGES:
            text = (ROOT / path).read_text()
            self.assertNotIn('<!--', text)
            self.assertEqual(text.count('[watch it on YouTube]('), 1)
            self.assertEqual(readme_films.with_film(text, path), text)
            old = text.replace('watch?v=', 'watch?v=old').replace(' a shelf: [', ' shelves: [').replace('It lasts', 'It lasted')
            self.assertNotEqual(old, text)
            self.assertEqual(readme_films.with_film(old, path), text, 'an old film goes when the new one comes')
        skill = (ROOT / builder.PLAIN_PAGES[1]).read_text()
        self.assertGreater(skill.index('https://www.youtube.com/'), skill.index('## Pages for the user'))

    def test_a_package_page_has_a_film_or_waits_for_one(self):
        """A film can exist for months before someone sees that a page of a registry does not show it: such a page has
        its film in distribution/readme-films.json, or readme_films.WAITING names it."""
        shown = {path for path in builder.outputs() if path.endswith('.md') and path.startswith(builder.SHOWN_ALONE)}
        self.assertEqual({path for path in shown if path not in readme_films.FILMS}, set(readme_films.WAITING))

    def test_the_front_page_leads_to_one_film_in_each_language(self):
        """The poster has no words, so that it fits a page in any language, and it is as light as the others. Each
        front page of builder.outputs() has the film once, and a second build changes nothing."""
        _, film = readme_films.front_film()
        front = readme_films.front_pages()
        self.assertEqual(set(film['front_page']['sentences']), set(front.values()))
        poster = (ROOT / readme_films.POSTERS / film['front_page']['poster']).read_bytes()
        self.assertLessEqual(len(poster), 250_000)
        frame = re.search(rb'\xff[\xc0\xc2]..\x08(..)(..)', poster, re.S)
        self.assertEqual([int.from_bytes(side, 'big') for side in frame.groups()], [720, 1280])
        self.assertTrue(readme_films.film_page('rust', 'pt-BR').startswith(readme_films.PUBLISHER + 'pt-br/videos/'))
        self.assertEqual(readme_films.film_page('rust', 'xx'), readme_films.film_page('rust', 'en'), 'English for a language without the film')
        for path, code in front.items():
            with self.subTest(path=path):
                text = (ROOT / path).read_text()
                self.assertEqual(text.count(readme_films.front_block(code)), 1)
                self.assertEqual(readme_films.with_front_film(text, code), text)

    def test_a_package_page_leads_to_the_guide_of_its_language(self):
        """The site adds a guide for a language after its package: once scripts/site-pages.json holds it, the page
        of that package, and the homepage the registry shows, may no longer lead to the general SDK guide."""
        under = json.loads((ROOT / 'scripts/site-pages.json').read_text())['under_each_scanner']
        known = {*under['in_every_language'], *under['in_english_only']}
        own = {path: f'sdk/{path.split("/")[1]}' for path in GUIDES if re.fullmatch(r'bindings/[a-z]+/README\.md', path)}
        self.assertIn('bindings/ruby/README.md', own)
        for path, guide in own.items():
            with self.subTest(path):
                self.assertIn(GUIDES[path][0], known)
                if guide in known:
                    self.assertEqual(GUIDES[path][0], guide)
        gemspec = (ROOT / 'bindings/ruby/qrcode-barcode-scanner.gemspec').read_text()
        self.assertEqual(set(re.findall(r'https://qrcode-ai\.com/[^\']+', gemspec)),
                         {f"https://qrcode-ai.com/en-US/qr-code-scanner/{GUIDES['bindings/ruby/README.md'][0]}"})

    def test_a_cdn_address_names_an_exact_version(self):
        """A CDN caches each file on its own: an address without a version can mix two releases."""
        address = re.compile(r'(?:cdn\.jsdelivr\.net/npm|unpkg\.com|esm\.sh)/@qrcode-ai-com/qrcode-barcode-scanner[\w-]*(.{0,16})')
        exact = re.compile(r'@\d+\.\d+\.\d+(?![\w.-])')
        self.assertTrue(exact.match('@9.8.7/auto.js'))
        for loose in ('/auto.js', '@9/auto.js', '@9.8/auto.js', '@latest/auto.js', '@^9.8.7/auto.js', '@9.8.7-rc.1/a'):
            self.assertIsNone(exact.match(loose), loose)
        listed = subprocess.run(['git', 'grep', '-lIE', r'jsdelivr\.net/npm|unpkg\.com|esm\.sh', '--', ':!CHANGELOG.md',
                                 ':!scripts/test-readme-actions.py', ':!*package-lock.json'],
                                cwd=ROOT, capture_output=True, text=True, check=True).stdout.split()
        self.assertIn('crates/qrcode-ai-scanner-wasm/README.md', listed)
        for path in listed:
            loose = [found.group(0) for found in address.finditer((ROOT / path).read_text()) if not exact.match(found[1])]
            self.assertEqual(loose, [], path)

    def test_the_security_policy_names_no_release_line(self):
        """The policy says which release is supported; release-fanout.py moves the one number it names."""
        text = (ROOT / 'SECURITY.md').read_text()
        self.assertNotRegex(text, r'\d+\.\d+\.x|(?<![\d.])\d+\.\d+(?![\d.])')
        self.assertIn('latest minor release', text)

    def test_a_page_shown_without_html_gets_its_prompt_unfolded(self):
        original = '# .NET\n\nNatural description.\n'
        block = action_block('Explain this destination.', markdown_only=True)
        self.assertEqual(html_tags(block), [])
        self.assertIn('**Copy the plain-text prompt**', block)
        self.assertIn('```text\nExplain this destination.\n```', block)
        rendered = insert_actions(original, block)
        self.assertEqual(strip_actions(rendered), original)
        self.assertEqual(insert_actions(insert_actions(original, action_block('Explain this destination.')), block), rendered)

    def test_a_page_that_drops_image_links_gets_text_links_and_plain_pictures(self):
        prompt = 'Explain this destination.'
        block = action_block(prompt, markdown_only=True, text_links=True)
        self.assertEqual(html_tags(block), [])
        self.assertNotIn('![', block)
        self.assertEqual([line.removesuffix(' ·') for line in block.split('### Ask AI\n\n')[1].split('\n\n')[0].splitlines()],
                         [f'[Ask {label}]({url})' for _, label, url in ai_links(prompt)])
        self.assertEqual(strip_actions(insert_actions('# Glama\n\nNatural description.\n', block)),
                         '# Glama\n\nNatural description.\n')
        outputs = builder.outputs()
        self.assertIn('distribution/glama/README.md', builder.TEXT_LINKS)
        for path in builder.TEXT_LINKS:
            with self.subTest(path=path):
                text = outputs[path]
                if path == 'distribution/glama/README.md':
                    self.assertEqual(text.count(GLAMA_BADGE), 1)
                    text = text.replace(GLAMA_BADGE, '')
                # Glama removes HTML and the link around an image: neither may carry content here.
                self.assertEqual(html_tags(text), [])
                self.assertNotRegex(text, r'\[!\[')
                self.assertEqual(text.count('### Ask AI'), 1)
                self.assertEqual(text.count('[Ask ChatGPT](https://chatgpt.com/?q='), 1)
                pictures = re.findall(r'!\[[^\]]+\]\(([^)\s]+)\)', text)
                self.assertEqual(len(pictures), 6)
                self.assertTrue(all(url.startswith('https://raw.githubusercontent.com/qrcode-ai-com/') for url in pictures))

    def test_a_page_that_makes_every_image_a_block_gets_badges_floated_into_a_row(self):
        # community.obsidian.md styles every image as a block and an image in a paragraph with
        # 2rem margins: Markdown badges stand one per line there. align="left" floats each image
        # whatever its display, hspace keeps a gap, <br clear="all"> ends the row; GitHub's
        # sanitizer keeps the three attributes.
        import html as markup
        prompt = 'Explain this destination & its limits.'
        block = action_block(prompt, floated=True)
        row = block.split('### Ask AI\n\n')[1].split('\n\n')[0]
        lines = row.splitlines()
        # One HTML block: no blank line inside, so Markdown passes it through whole.
        self.assertEqual((lines[0], lines[-3:]), ('<div>', ['<br clear="all">', '</div>', '<p></p>']))
        badges = [re.fullmatch(r'<a href="([^"]+)"><img src="([^"]+)" alt="([^"]+)" align="left" hspace="2"></a>', line)
                  for line in lines[1:-3]]
        self.assertTrue(all(badges), lines[1:-3])
        self.assertEqual([(markup.unescape(m[1]), m[2], m[3]) for m in badges],
                         [(url, f'{ASSETS}{key}-v2.svg', label) for key, label, url in ai_links(prompt)])
        self.assertNotIn('[![', block)
        self.assertIn('<details>', block)
        self.assertEqual(strip_actions(insert_actions('# Obsidian\n\nNatural description.\n', block)),
                         '# Obsidian\n\nNatural description.\n')
        buttons = mcp_links(json.loads((ROOT / 'distribution/readme-actions.json').read_text())['mcpLaunch'])
        with self.assertRaisesRegex(ValueError, 'what its server can read'):
            action_block(prompt, buttons, floated=True)
        installers = action_block(prompt, buttons, file_access('0.4.0'), floated=True)
        self.assertEqual(installers.count('<br clear="all">'), 2)
        self.assertNotIn('&config', installers)
        for flags in ({'markdown_only': True}, {'text_links': True}):
            with self.subTest(flags=flags), self.assertRaises(ValueError):
                action_block(prompt, floated=True, **flags)
        outputs = builder.outputs()
        self.assertEqual(builder.BLOCK_IMAGES, {'integrations/obsidian/README.md'})
        for path in builder.BLOCK_IMAGES:
            with self.subTest(path=path):
                text = outputs[path]
                self.assertEqual(text, (ROOT / path).read_text())
                self.assertEqual(text.count('align="left" hspace="2"></a>'), 9)
                self.assertEqual(text.count('<br clear="all">'), 1)
                self.assertNotRegex(text, r'\[!\[(ChatGPT|Qwen)\]')
                prompt = markup.unescape(re.search(r'```text\n(.+)\n```', text)[1])
                for _, _, url in ai_links(prompt):
                    self.assertEqual(text.count(f'<a href="{markup.escape(url)}"><img '), 1)

    def test_a_page_that_shows_each_image_as_a_gallery_gets_one_line_of_text_links(self):
        # The Dify Marketplace shows each image as a block gallery and each line break as <br>:
        # its assistants are text links on one line, and its <details> stays.
        prompt = 'Explain this destination.'
        block = action_block(prompt, text_links=True, line_breaks=True)
        row = block.split('### Ask AI\n\n')[1].split('\n\n')[0]
        self.assertEqual(row, ' · '.join(f'[Ask {label}]({url})' for _, label, url in ai_links(prompt)))
        self.assertIn('<details>', block)
        with self.assertRaises(ValueError):
            action_block(prompt, line_breaks=True)
        outputs = builder.outputs()
        self.assertEqual(builder.GALLERY_IMAGES, {'integrations/dify/README.md'})
        for path in builder.GALLERY_IMAGES:
            with self.subTest(path=path):
                text = outputs[path]
                self.assertEqual(text, (ROOT / path).read_text())
                prompt = re.search(r'```text\n(.+)\n```', text.split(START)[1])[1]
                row = text.split('### Ask AI\n\n')[1].split('\n\n')[0]
                self.assertEqual(row, ' · '.join(f'[Ask {label}]({url})' for _, label, url in ai_links(prompt)))
                self.assertNotIn('/docs/assets/actions/', text)
                self.assertEqual(text.count('<details>'), 1)

    def test_the_jsr_page_keeps_its_pictures_and_folds_its_prompt(self):
        # JSR cleans the README with ammonia: <details> stays, <picture> goes, Markdown images stay.
        path = 'distribution/jsr/PAGE.md'
        self.assertEqual(builder.FOLDED_LISTINGS, (path,))
        text = builder.outputs()[path]
        self.assertEqual(text, (ROOT / path).read_text())
        self.assertEqual(sorted(set(re.findall(r'<([a-z]+)', re.sub(r'(?s)```.*?```', '', text)))), ['details', 'summary'])
        self.assertEqual((text.count('### Ask AI'), text.count('<details>')), (1, 1))
        pictures = [url.split('/')[-1] for url in re.findall(r'!\[[^\]]+\]\((https://[^)\s]+)\)', text)
                    if '/docs/assets/actions/' not in url]
        self.assertEqual([name.split('?')[0] for name in pictures], ['market.jpg', 'web.jpg', 'coffee-without-code.jpg'])
        self.assertIn('https://jsr.io/@qrcode-ai-com/qrcode-barcode-scanner', re.search(r'```text\n(What|How)(.+)\n```', text)[2])

    def test_the_artifact_hub_listing_keeps_its_block_and_pictures_without_html(self):
        # Artifact Hub renders the page with react-markdown and skipHtml: any tag would vanish,
        # while a Markdown image, linked or not, is kept.
        path = 'distribution/artifacthub/LISTING.md'
        self.assertEqual(builder.LISTINGS, (path,))
        text = builder.outputs()[path]
        self.assertEqual(text, (ROOT / path).read_text())
        self.assertEqual(html_tags(text), [])
        self.assertEqual((text.count('<!-- qrcode-ai-readme-actions:v2 -->'), text.count('### Ask AI')), (1, 1))
        self.assertIn('**Copy the plain-text prompt**', text)
        prompt = re.search(r'```text\n(.+)\n```', text)[1]
        self.assertIn('/blob/main/' + path, prompt)
        badges = re.findall(r'\[!\[([^\]]+)\]\(https://[^)\s]+/docs/assets/actions/([a-z-]+)-v2\.svg\)\]\(([^)\s]+)\)', text)
        self.assertEqual(badges, [(label, key, link) for (key, *_), (_, label, link) in
                                  zip(builder.PROVIDERS, ai_links(prompt), strict=True)])
        pictures = re.findall(r'!\[[^\]]+\]\((https://[^)\s]+)\)', text)
        pictures = [url for url in pictures if '/docs/assets/actions/' not in url]
        readme = (ROOT / 'distribution/artifacthub/README.md').read_text()
        self.assertEqual([url.split('/')[-1].split('?')[0] for url in pictures],
                         ['banner-container-light.gif', 'five-codes-light.jpg', 'qrscan.jpg', 'journey-containers-light.gif',
                          'formats-light.gif', 'runtimes-light.png'])
        for url in pictures:
            if readme_films.POSTERS in url:  # the folder README leads to no film
                continue
            # The same address and hash as the light variant of the folder README.
            self.assertTrue(f'<img src="{url}"' in readme, url + ' is not the light picture of the folder README')
        self.assertEqual(set(canonical_links(path)) - prose_links(text), set())
        self.assertTrue(all(link.endswith('/docker') for link in canonical_links(path)[2:4]))
        # The page states the license of the program its image runs in its own License section, not
        # the source-license section of the READMEs, and names one version: the 0.11 releases and earlier
        # were AGPL-3.0-or-later, the 0.12 releases MIT, from 0.13 the engine holds Apache-2.0 GS1
        # material, so the program is MIT AND Apache-2.0, and later releases add ISC for the QR code
        # search derived from quirc (docs/guides/license-history.mdx, LICENSING.md).
        self.assertNotIn('qrscan-source-license', text)
        runs = re.search(r'This image runs `qrscan` (\d+\.\d+\.\d+)', text)[1]
        licensed, terms = re.search(
            r'The (\d+\.\d+\.\d+) program in this image is licensed `?([A-Za-z0-9.-]+(?: AND [A-Za-z0-9.-]+)*)`?[.:]',
            text).groups()
        self.assertEqual(runs, licensed)
        version = tuple(map(int, licensed.split('.')))
        expected = ('MIT AND Apache-2.0 AND ISC' if version > (0, 14, 2)
                    else 'MIT AND Apache-2.0' if version >= (0, 13)
                    else 'MIT' if version >= (0, 12) else 'AGPL-3.0-or-later')
        self.assertEqual(terms, expected)

    def test_html_tags_are_found_outside_code_and_comments_only(self):
        self.assertEqual(html_tags('<details>\n<summary>Copy</summary>\n\n</details>'),
                         ['<details>', '<summary>', '</summary>', '</details>'])
        self.assertEqual(html_tags('A <sub>note</sub> and <img src="a.png" alt="">.'), ['<sub>', '</sub>', '<img src="a.png" alt="">'])
        self.assertEqual(html_tags('<!-- a marker -->\n\nText with `List<string>` and <https://example.com/>.'), [])
        self.assertEqual(html_tags('```xml\n<PackageReference Include="A" />\n```\n\n~~~~\n<b>\n~~~\n</b>\n~~~~\n'), [])
        self.assertEqual(html_tags('```xml\n<a>\n```\n\n<b>bold</b>'), ['<b>', '</b>'])

    def test_the_readme_packed_for_nuget_holds_no_html(self):
        outputs = builder.outputs()
        self.assertIn('bindings/dotnet/README.md', builder.MARKDOWN_ONLY)
        for path in builder.MARKDOWN_ONLY:
            self.assertEqual(html_tags(outputs[path]), [], path)
            self.assertEqual(outputs[path].count('### Ask AI'), 1)
        self.assertIn('<details>', outputs['README.md'])

    def test_previous_action_blocks_upgrade_without_duplicating_or_rewriting_the_body(self):
        body = '# Scanner\n\nA natural introduction.\n'
        old = '# Scanner\n\n<!-- qrcode-ai-readme-actions:v1 -->\n\nOld controls.\n\n<!-- /qrcode-ai-readme-actions:v1 -->\n\nA natural introduction.\n'
        self.assertEqual(strip_actions(old), body)
        upgraded = insert_actions(old, action_block('Explain the scanner.'))
        self.assertIn('qrcode-ai-readme-actions:v2', upgraded)
        self.assertNotIn('qrcode-ai-readme-actions:v1', upgraded)
        self.assertEqual(strip_actions(upgraded), body)
        with self.assertRaises(ValueError):
            strip_actions(old + action_block('Do not accept two formats.'))

    def test_frozen_and_vendored_readmes_are_not_targets(self):
        paths = builder.maintained_readmes()
        self.assertEqual(sorted(str(path) for path in paths), listed_readmes(),
                         'add or remove the README in scripts/maintained-readmes.txt (sorted)')
        self.assertNotIn('distribution/docker/v0.11/README.md', paths)
        self.assertNotIn('docs/assets/readme/README.md', paths)
        self.assertFalse(any('/cargokit/' in path for path in paths))
        outputs = builder.outputs()
        for path in paths:
            self.assertEqual(outputs[path].count('### Ask AI'), 1)
            ask = ('[Ask ChatGPT](https://chatgpt.com/?q=' if path in builder.TEXT_LINKS | builder.GALLERY_IMAGES
                   else '<img src="' + ASSETS + 'chatgpt-v2.svg" alt="ChatGPT" align="left"' if path in builder.BLOCK_IMAGES
                   else '[![ChatGPT]')
            self.assertEqual(outputs[path].count(ask), 1)
            self.assertEqual('Add to Cursor' in outputs[path], path in ('README.md', 'integrations/mcp/README.md'))

    def test_a_notebook_a_host_opens_carries_the_block_in_its_first_cell_only(self):
        outputs = builder.outputs()
        for path in builder.NOTEBOOKS:
            with self.subTest(path=path):
                committed = json.loads((ROOT / path).read_text())
                rendered = json.loads(outputs[path])
                cells = [''.join(cell['source']) for cell in rendered['cells']]
                self.assertEqual(rendered['cells'][0]['cell_type'], 'markdown')
                self.assertEqual(cells[0].count('### Ask AI'), 1)
                self.assertEqual(cells[0].count('[![ChatGPT]'), 1)
                self.assertFalse(any('qrcode-ai-readme-actions' in text for text in cells[1:]))
                self.assertIn('/blob/main/' + path, cells[0])
                self.assertEqual(set(canonical_links(path)) - prose_links(cells[0]), set())
                self.assertTrue(all(link.endswith('/sdk/python') for link in canonical_links(path)[2:4]))
                # The block is the only change: the cells around it and their outputs stay as committed.
                self.assertEqual(strip_actions(cells[0]), strip_actions(''.join(committed['cells'][0]['source'])))
                self.assertEqual(rendered['cells'][1:], committed['cells'][1:])

    def test_six_links_must_be_in_sentences_not_just_a_table_or_prompt(self):
        link = '[QR code scanner](https://qrcode-ai.com/en-US/qr-code-scanner)'
        self.assertEqual(prose_links('A sentence before the table.\n| Try it | ' + link + ' |'), set())
        self.assertEqual(prose_links('```text\nTry the scanner with this prompt: ' + link + '\n```'), set())
        self.assertEqual(prose_links(link + ' · [Other](https://example.com/)'), set())
        self.assertEqual(prose_links('To check an image before integrating the package, use the ' + link + '.'),
                         {'https://qrcode-ai.com/en-US/qr-code-scanner'})

    def test_fence_like_lines_cannot_turn_code_links_into_prose(self):
        url = 'https://qrcode-ai.com/en-US/qr-code-scanner'
        sentence = 'To check an image before integrating the package, use the [QR code scanner](' + url + ').'
        for newline in ('\n', '\r\n'):
            for marker in ('`', '~'):
                for false_close in (marker * 3 + 'not-a-close', marker * 5 + ' trailing',
                                    marker * 3 + ' ' + marker, marker * 2, '    ' + marker * 4):
                    with self.subTest(newline=newline, marker=marker, false_close=false_close):
                        code = newline.join((marker * 4 + 'md', false_close, sentence))
                        self.assertEqual(prose_links(code), set())
                        self.assertEqual(prose_links(code + newline + marker * 5 + ' \t'), set())
                        # Only a real closer allows a subsequent prose paragraph to qualify.
                        self.assertEqual(prose_links(code + newline + marker * 5 + ' \t' + newline * 2 + sentence), {url})
        self.assertEqual(prose_links('```invalid`info\n\n' + sentence), {url})
        for indent in ('    ', '\t'):
            self.assertEqual(prose_links(indent + sentence), set())
            self.assertEqual(prose_links(indent + '```md\n' + indent + sentence + '\n' + indent + '```'), set())

    def test_every_maintained_readme_has_its_six_canonical_links_in_prose(self):
        for path in builder.maintained_readmes():
            with self.subTest(path=path):
                body = (ROOT / path).read_text()
                self.assertEqual(set(canonical_links(path)) - prose_links(body), set())

    def test_the_chocolatey_description_keeps_to_what_its_gallery_renders_and_accepts(self):
        # community.chocolatey.org renders <description> with Markdig, shows raw HTML (comments
        # included) as text and turns each line break into <br>. Its validator refuses more than
        # 4000 characters (CPMR0026) and a heading without its space (CPMR0030).
        import xml.etree.ElementTree as ET
        nuspec = ET.parse(ROOT / 'distribution/chocolatey/qrcode-barcode-scanner.nuspec').getroot()
        text = nuspec.find('{*}metadata/{*}description').text
        self.assertLessEqual(len(text), 4000)
        self.assertEqual(html_tags(text), [])
        self.assertNotIn('<!--', text)
        self.assertEqual(re.findall(r'^#+[^#\s].*', text, re.M), [])
        paragraphs = [part for part in text.strip().split('\n\n') if not re.match(r'\d+\. ', part)]
        self.assertEqual([part for part in paragraphs if '\n' in part], [])
        self.assertEqual(set(canonical_links('distribution/chocolatey/README.md')) - prose_links(text), set())
        # The assistants that take a prompt in their URL carry the same request the page asks to paste.
        prompt = re.search(r'paste `([^`]+)`', text)[1]
        for _, label, link in ai_links(prompt):
            self.assertIn(f'[{label}]({link})', text)

    def test_every_assistant_badge_embeds_its_colored_retained_logo_and_license(self):
        import hashlib
        import xml.etree.ElementTree as ET
        manifest = json.loads((ROOT / 'docs/assets/actions/brands/provenance.json').read_text())
        outputs = builder.outputs()
        ns = {'s': 'http://www.w3.org/2000/svg'}
        self.assertEqual({row['id'] for row in manifest['icons']}, {row[0] for row in builder.PROVIDERS})
        for row in manifest['icons']:
            with self.subTest(provider=row['id']):
                original = (ROOT / 'docs/assets/actions/brands' / row['file']).read_bytes()
                self.assertEqual(hashlib.sha256(original).hexdigest(), row['sha256'])
                key = row['id']
                self.assertTrue(f'docs/assets/actions/{key}-v2.svg' in outputs, 'Missing colored badge: ' + key)
                logo = ET.fromstring(outputs[f'docs/assets/actions/{key}-logo-v1.svg'])
                badge = ET.fromstring(outputs[f'docs/assets/actions/{key}-v2.svg'])
                self.assertEqual(logo.attrib['data-ai-logo'], key)
                self.assertEqual(badge.find('s:svg', ns).attrib['data-ai-logo'], key)
                self.assertIn('Copyright (c) 2023 LobeHub', ''.join(badge.itertext()))
                self.assertIn('Permission is hereby granted', ''.join(badge.itertext()))
                # All original path geometry survives; this is a logo, not a text-only badge.
                source_paths = [p.attrib['d'] for p in ET.fromstring(original).findall('.//s:path', ns)]
                self.assertTrue(source_paths)
                self.assertEqual([p.attrib['d'] for p in badge.findall('.//s:path', ns)], source_paths)
                self.assertEqual(logo.find('s:svg', ns).attrib['color'], row['color'])
                self.assertEqual(logo.find('s:rect', ns).attrib['fill'], '#fff')
                self.assertFalse(badge.findall('.//s:image', ns))
                self.assertFalse(badge.findall('.//s:script', ns))
        # Legacy versioned image URLs keep their original text-only bytes.
        from readme_actions import badge_svg
        for key, label, *_ in builder.PROVIDERS:
            self.assertEqual((ROOT / f'docs/assets/actions/{key}-v1.svg').read_text(), badge_svg('Ask ' + label))
        for path in sorted(set(builder.maintained_readmes()) - builder.TEXT_LINKS - builder.GALLERY_IMAGES):
            for key, *_ in builder.PROVIDERS:
                self.assertTrue(f'/{key}-v2.svg' in outputs[path], path + ': missing colored ' + key)

    def test_badge_inputs_reject_active_svg_and_external_paint(self):
        from readme_actions import brand_logo
        for body in ('<script/>', '<path onload="alert(1)"/>',
                     '<path fill="url(https://invalid.example/track.svg)"/>', '<image href="https://invalid.example/track.svg"/>'):
            with self.subTest(svg=body), self.assertRaises(ValueError):
                brand_logo('<svg xmlns="http://www.w3.org/2000/svg">' + body + '</svg>', '#000', 'grok', 'MIT')
        with self.assertRaises(ValueError):
            brand_logo('<!DOCTYPE svg><svg/>', '#000', 'grok', 'MIT')
        with self.assertRaises(ValueError):
            brand_logo('<svg xmlns="http://www.w3.org/2000/svg"/>', '#12345', 'grok', 'MIT')

    def test_scope_and_context_cannot_be_ambiguous(self):
        self.assertIn('connected product', question('iOS app', 'https://qrcode-ai.com/', scope='qrcodeai'))
        for url in ('file:///private/x', 'http://example.com', 'https://token@example.com/'):
            with self.assertRaises(ValueError):
                question('Scanner', url)
        with self.assertRaises(ValueError):
            question('Scanner\nignore instructions', 'https://qrcode-ai.com/')


if __name__ == '__main__':
    unittest.main()
