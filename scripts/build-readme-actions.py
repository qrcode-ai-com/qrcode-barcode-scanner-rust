#!/usr/bin/env python3
"""Render/check the maintained README badges; never change frozen evidence."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tomllib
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
# Sources that another repository publishes as its README.md: scripts/stage-publisher-site.py
# writes REPOSITORY.md as the README of qrcode-ai-com/qrcode-ai-com.github.io.
STAGED_AS_README = ('distribution/publisher/REPOSITORY.md',)
# Notebooks a host opens as their page (Colab, Binder, Kaggle): the block goes in the first cell,
# which shows the notebook's title. Their code cells and outputs are never touched.
NOTEBOOKS = ('examples/notebooks/scan-images.ipynb', 'examples/kaggle/qrcode-barcode-scanner-demo.ipynb')

# A page that is a file of a published version, by the SHA-256 it was published with. It stays byte
# for byte what users installed: the skill 0.2.6 is five files, and `agents-v0.4.0` holds this one.
# The next version of the skill changes the file, and from then on this script writes it again.
PUBLISHED = {
    'skills/qrcode-barcode-scanner/README.md':
        'f83401717351bb0dec336e88ea35ad7f0a143a5d3bc0294494dfb51357533cbf',
}


def published(path, data=None):
    """True while a page still holds the bytes of the version users installed."""
    data = (ROOT / path).read_bytes() if data is None else data
    return hashlib.sha256(data).hexdigest() == PUBLISHED.get(path)


def maintained_readmes():
    paths = subprocess.check_output(['git', 'ls-files', '*README.md', 'README.md', *STAGED_AS_README],
                                    cwd=ROOT, text=True).splitlines()
    rules = tomllib.loads((ROOT / 'distribution/releases/pins.toml').read_text())
    frozen = [pattern for rule in rules['frozen'] for pattern in rule['paths']]
    from fnmatch import fnmatch
    return [path for path in paths if '/cargokit/' not in path and not any(fnmatch(path, pattern) for pattern in frozen)]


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
    result = {}
    for path in maintained_readmes():
        if published(path):
            continue
        text = (ROOT / path).read_text()
        config = launch.get(path)
        block = action_block(prompt_of(path, text), mcp_links(config) if config else (),
                             file_access(config['args'][2].rsplit('@', 1)[1]) if config else '', markdown_only=path in MARKDOWN_ONLY | TEXT_LINKS,
                             text_links=path in TEXT_LINKS | GALLERY_IMAGES, floated=path in BLOCK_IMAGES,
                             line_breaks=path in GALLERY_IMAGES)
        result[path] = insert_actions(text, block)
    for path in LISTINGS:
        text = (ROOT / path).read_text()
        result[path] = insert_actions(text, action_block(prompt_of(path, text), markdown_only=True))
    for path in NOTEBOOKS:
        notebook = json.loads((ROOT / path).read_text())
        first = notebook['cells'][0]
        text = ''.join(first['source'])
        first['source'] = insert_actions(text, action_block(prompt_of(path, text))).splitlines(keepends=True)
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
