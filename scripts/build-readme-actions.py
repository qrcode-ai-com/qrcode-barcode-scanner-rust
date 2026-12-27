#!/usr/bin/env python3
"""Render/check the maintained README badges; never change frozen evidence."""
import argparse
import json
from pathlib import Path
import re
import subprocess
import tomllib
from readme_films import film_of, front_pages, with_film, with_front_film
from readme_languages import language_line
from readme_prose import canonical_links
from readme_actions import (DEFAULT_ASK, PROVIDERS, action_block, badge_svg, brand_logo, file_access, insert_actions,
                            mcp_links, question, strip_actions)

ROOT = Path(__file__).resolve().parents[1]
REPOSITORY = 'https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/'
# nuget.org renders a README with HTML disabled and removes its comments: a tag would be shown as text.
# The README packed for it gets its prompt unfolded, and holds no HTML of its own.
MARKDOWN_ONLY = {'bindings/dotnet/README.md'}
# Glama shows a README with its HTML removed, its comments stripped and the link around an image
# dropped. The README staged for it (scripts/stage-glama-package.py) gets its assistants as text
# links and its prompt unfolded; its pictures are plain Markdown images.
TEXT_LINKS = {'distribution/glama/README.md'}
# The Dify Marketplace shows every image of a README as a block of its own, an image gallery whose
# click opens a preview over the page as well as the link, whatever the markup: badges cannot form
# a row there. It also turns each line break of a paragraph into <br>. The README packed for it
# gets its assistants as text links on one line; its HTML is kept.
GALLERY_IMAGES = {'integrations/dify/README.md'}
# community.obsidian.md renders the README of the plugin's repository with a stylesheet that makes
# every image a block (`img { display: block }`) and gives an image in a paragraph 2rem margins:
# linked badges would stand one per line. The README staged for it gets its badges as images that
# float into a row (readme_actions.floated_badges); its sanitizer keeps align and clear.
BLOCK_IMAGES = {'integrations/obsidian/README.md'}
# Pages a registry shows from a raw Markdown file, outside the maintained READMEs. Artifact Hub
# renders the page of a container image (distribution/artifacthub/LISTING.md, pinned to a commit
# by the image's readme-url) with react-markdown and skipHtml: every HTML tag and comment is
# dropped, while a Markdown image and an image inside a link are kept. The page gets its
# assistants as linked badges and its prompt unfolded. It states the license of the program its
# image runs in its own License section, so it gets no source-license section
# (scripts/build-readme-licensing.py reads the READMEs only).
LISTINGS = ('distribution/artifacthub/LISTING.md',)
# The page JSR shows is distribution/jsr/PAGE.md, staged as README.md. JSR keeps the folded prompt and
# drops <picture>, so its pictures and its badges are Markdown images.
FOLDED_LISTINGS = ('distribution/jsr/PAGE.md',)
# The page of the Wasmer registry and the skill, whose SKILL.md is its page on ClawHub, have no assistants: they
# get their film alone, and hold no comment.
PLAIN_PAGES = ('distribution/wasmer/PAGE.md', 'skills/qrcode-barcode-scanner/SKILL.md')
# READMEs a reviewed directory shows as the text of a listing. Anthropic's directory allows no
# advertising in a plugin and holds a README whose pictures are HTML; Antigravity's marketplace
# shows its README before an install, beside its own buttons. These pages get no badges, no
# assistant links and no license block; each states its license in its last section. Hermes's
# marketplace shows the README of `hermes` in its page and drops the HTML.
LISTING_READMES = ('integrations/agent-plugin/.antigravity-plugin/README.md',
                   'integrations/agent-plugin/claude-directory/README.md',
                   'integrations/agent-plugin/hermes/README.md')
# Sources that another repository publishes as its README.md: scripts/stage-publisher-site.py
# writes REPOSITORY.md as the README of qrcode-ai-com/qrcode-ai-com.github.io.
STAGED_AS_README = ('distribution/publisher/REPOSITORY.md',)
# Notebooks a host opens as their page (Colab, Binder, Kaggle): the block goes in the first cell,
# which shows the notebook's title. Their code cells and outputs are never touched. The poster of their
# film is FILM_WIDTH wide, as in the notebooks of the other languages (examples/notebooks/languages.py).
NOTEBOOKS = ('examples/notebooks/scan-images.ipynb', 'examples/kaggle/qrcode-barcode-scanner-demo.ipynb')
FILM_WIDTH = 640


# Pages a registry, a store or a marketplace shows on its own, away from the repository and its line of
# languages: they lead to the front page in the reader's language. GS1 rules have no translated page.
SHOWN_ALONE = ('crates/', 'bindings/', 'integrations/', 'distribution/docker/', 'distribution/http/',
               'distribution/mcpb/', 'distribution/jsr/', 'distribution/npm/', 'distribution/wasmer/',
               'distribution/glama/', 'distribution/artifacthub/')
NOT_THE_SCANNER = ('crates/qrcode-ai-gs1/',)
# The check of the Dify Marketplace refuses a README.md that holds a Chinese or Japanese character, the name
# of a language included: this page names those languages in English.
NAMED_IN_ENGLISH = {'integrations/dify/README.md'}


def languages_of(path):
    return (language_line(path in NAMED_IN_ENGLISH) if path.startswith(SHOWN_ALONE) and not path.startswith(NOT_THE_SCANNER)
            and '/example' not in path else '')


def maintained_readmes():
    paths = subprocess.check_output(['git', 'ls-files', '*README.md', 'README.md', *STAGED_AS_README],
                                    cwd=ROOT, text=True).splitlines()
    rules = tomllib.loads((ROOT / 'distribution/releases/pins.toml').read_text())
    frozen = [pattern for rule in rules['frozen'] for pattern in rule['paths']]
    from fnmatch import fnmatch
    return [path for path in paths if '/cargokit/' not in path and path not in LISTING_READMES
            and not any(fnmatch(path, pattern) for pattern in frozen)]


def summary_of(text, limit=320):
    """The first sentence paragraph of a page as plain text, cut after a whole sentence."""
    paragraphs = [part.replace('\n', ' ').strip() for part in strip_actions(text).split('\n\n')]
    found = next((part for part in paragraphs if len(part) > 60 and not part.startswith(('#', '[', '|', '<', '!', '```', '>'))), '')
    found = re.sub(r'\[([^\]]+)\]\([^)]+\)', r'\1', found)
    found = re.sub(r'[`<>*]', '', found)
    if len(found) <= limit:
        return found
    whole = re.match(r'.*[.!?](?= )', found[:limit + 1])
    return whole[0] if whole else found[:limit].rsplit(' ', 1)[0] + ' [...]'


def prompt_of(path, text):
    """The assistant prompt of a document: the question of its reader (distribution/readme-actions.json),
    its title, its summary, and the pages that answer: its own source and its six links, or, for a
    package, the pages its registry and its documentation serve."""
    readers = json.loads((ROOT / 'distribution/readme-actions.json').read_text())['readers'].get(path, {})
    title = re.sub(r'[`<>]', '', re.search(r'^# (.+)$', strip_actions(text), re.M)[1])
    pages = readers.get('pages') or [REPOSITORY + path]
    return question(title, pages[0], [*pages[1:], *canonical_links(path)], context=summary_of(text),
                    ask=readers.get('ask', DEFAULT_ASK))


def launches():
    """The server each page with install buttons installs. The repository's page names the reviewed
    public one. The server's own page is packed in its npm archive, so its buttons install that
    archive's version, as its written commands do."""
    reviewed = json.loads((ROOT / 'distribution/readme-actions.json').read_text())['mcpLaunch']
    package = json.loads((ROOT / 'integrations/mcp/package.json').read_text())
    own = {**reviewed, 'args': [*reviewed['args'][:2], f"{package['name']}@{package['version']}"]}
    return {'README.md': reviewed, 'integrations/mcp/README.md': own}


def outputs():
    launch = launches()
    front = front_pages()
    result = {path: with_front_film((ROOT / path).read_text(), code) for path, code in front.items()}
    for path in maintained_readmes():
        text = result.get(path) or (ROOT / path).read_text()
        config = launch.get(path)
        block = action_block(prompt_of(path, text), mcp_links(config) if config else (),
                             file_access(config['args'][2].rsplit('@', 1)[1]) if config else '', markdown_only=path in MARKDOWN_ONLY | TEXT_LINKS,
                             text_links=path in TEXT_LINKS | GALLERY_IMAGES, floated=path in BLOCK_IMAGES,
                             line_breaks=path in GALLERY_IMAGES, languages=languages_of(path),
                             film=film_of(path, poster=path not in TEXT_LINKS))
        result[path] = insert_actions(text, block)
    for path in LISTINGS:
        text = (ROOT / path).read_text()
        result[path] = insert_actions(text, action_block(prompt_of(path, text), markdown_only=True,
                                                         languages=languages_of(path), film=film_of(path)))
    for path in FOLDED_LISTINGS:
        text = (ROOT / path).read_text()
        result[path] = insert_actions(text, action_block(prompt_of(path, text), languages=languages_of(path),
                                                         film=film_of(path)))
    for path in PLAIN_PAGES:
        result[path] = with_film((ROOT / path).read_text(), path)
    for path in NOTEBOOKS:
        notebook = json.loads((ROOT / path).read_text())
        first = notebook['cells'][0]
        text = ''.join(first['source'])
        first['source'] = insert_actions(text, action_block(prompt_of(path, text), film=film_of(path, width=FILM_WIDTH))).splitlines(keepends=True)
        result[path] = json.dumps(notebook, indent=1, ensure_ascii=False) + '\n'
    brand_root = ROOT / 'docs/assets/actions/brands'
    marks = {row['id']: row for row in json.loads((brand_root / 'provenance.json').read_text())['icons']}
    license_text = (brand_root / 'LICENSE-Lobe-Icons.txt').read_text()
    for key, label, *_ in PROVIDERS:
        mark = marks[key]
        logo = brand_logo((brand_root / mark['file']).read_text(), mark['color'], key, license_text)
        result[f'docs/assets/actions/{key}-logo-v1.svg'] = logo
        result[f'docs/assets/actions/{key}-v2.svg'] = badge_svg('Ask ' + label, logo)
    for key, label, _ in mcp_links(launch['README.md']):
        result[f'docs/assets/actions/{key}-v1.svg'] = badge_svg(label)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    stale = []
    for path, expected in outputs().items():
        file = ROOT / path
        if not file.exists() or file.read_text() != expected:
            stale.append(path)
            if not args.check:
                file.parent.mkdir(parents=True, exist_ok=True)
                file.write_text(expected)
    if args.check and stale:
        raise SystemExit('Stale README actions: ' + ', '.join(stale))
    print(f'README actions: {len(maintained_readmes())} maintained documents; frozen and vendored documents excluded')


if __name__ == '__main__':
    main()
