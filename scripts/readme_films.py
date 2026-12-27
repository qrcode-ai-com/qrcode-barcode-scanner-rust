"""The film a package page leads to, from distribution/readme-films.json (stdlib only).

No registry of a package shows a player: crates.io, npm, PyPI, NuGet, pub.dev, Packagist, pkg.go.dev
and JSR keep a picture and a link. A film gives its address on YouTube, the READMEs that lead to it,
the sentence before the picture and the text of its poster, docs/assets/films/<name>.jpg. The sentence
holds the link too, for a page that drops the link around a picture. `sentences` gives another one to a
README whose reader does not do what the film shows, such as the one of a container for a film that
installs the command with Snap. A poster is the thumbnail of the
film at 1280x720 with a play button drawn over it, a JPEG of at most 250 KB. Each film has its words on
screen in English and captions in 40 languages on YouTube. scripts/add-film.py writes the row and the
poster of a film.

VS Code and its two marketplaces play a film: integrations/vscode/scripts/marketplace-readme.mjs
puts the player in the place of the poster of that page.

The front page, README.md and docs/readme/README.CODE.md, leads to one film in each of its languages: the
film whose row holds `front_page`, with a poster that has no words and one sentence for each language. Its
link opens the page of that film in the language, on the publisher site, whose sources give the address
(distribution/publisher). GitHub plays no YouTube address, and that page has the player.
"""
import hashlib
import json
from pathlib import Path
import re

from readme_actions import START as ACTIONS, sections
from readme_languages import LANGUAGES

ROOT = Path(__file__).resolve().parents[1]
POSTERS = 'docs/assets/films/'
RAW = 'https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/'
RECORD = json.loads((ROOT / 'distribution/readme-films.json').read_text())
FILMS = {page: (film.get('sentences', {}).get(page, film['sentence']), film['film'], f'{name}.jpg', film['poster'])
         for name, film in RECORD.items() for page in film['pages']}
# The pages that a registry, a store or a marketplace shows and that lead to no film: none shows their subject yet.
WAITING = (
    'bindings/flutter/README.md', 'bindings/kotlin/README.md', 'bindings/ruby/README.md', 'bindings/swift/README.md',
    'bindings/swift/package/README.md', 'crates/qrcode-ai-gs1/README.md', 'integrations/activepieces/README.md',
    'integrations/adobe-express/README.md', 'integrations/canva-connect/README.md', 'integrations/canva/README.md',
    'integrations/dify/README.md', 'integrations/make/README.md', 'integrations/n8n/template/README.md',
    'integrations/photoshop-uxp/README.md', 'integrations/raycast/README.md', 'integrations/replicate/README.md',
    'integrations/wasm-inline/README.md', 'integrations/zapier/README.md', 'distribution/mcpb/README.md',
    # Pages of this repository only: the registry shows another file.
    'bindings/flutter/example/README.md',
    'bindings/flutter/example/ios/Runner/Assets.xcassets/LaunchImage.imageset/README.md',
    'crates/qrcode-ai-scanner-wasm/examples/README.md', 'distribution/artifacthub/README.md',
    'distribution/jsr/README.md', 'distribution/wasmer/README.md',
)
SITE = 'distribution/publisher/'
PUBLISHER = 'https://qrcode-ai-com.github.io/'
FRONT_START, FRONT_END = '<!-- qrcode-ai-readme-film:v1 -->', '<!-- /qrcode-ai-readme-film:v1 -->'
UNSPACED = ('ja', 'zh-CN', 'zh-TW')  # the languages that write no space between two sentences


def marked(name):
    """The address of a poster, with the mark of the file, so that a page that keeps a copy of a picture
    fetches a new one."""
    return f'{RAW}{POSTERS}{name}?v={hashlib.sha256((ROOT / POSTERS / name).read_bytes()).hexdigest()[:12]}'


def film_of(path, poster=True, width=None):
    """The paragraphs that lead to the film of the README at PATH, or an empty text.

    Without POSTER, the sentence alone: a play button on a page that drops its link opens nothing. WIDTH
    draws the poster that wide, for a notebook, whose cells are as wide as the window."""
    if path not in FILMS:
        return ''
    sentence, film, name, words = FILMS[path]
    if not re.fullmatch(r'https://www\.youtube\.com/watch\?v=[\w-]{11}', film) or not words:
        raise ValueError('A film needs its YouTube address and the text of its poster')
    said = f'{sentence}: [watch it on YouTube]({film}), with captions in 40 languages.'
    if not poster:
        return said
    source = marked(name)
    if width:
        return f'{said}\n\n<a href="{film}"><img src="{source}" width="{width}" alt="{words}"></a>'
    return f'{said}\n\n[![{words}]({source})]({film})'


def strip_film(text):
    """TEXT without the two paragraphs of film_of."""
    return re.sub(r'[^\n]+: \[watch it on YouTube\]\([^\n]+\n\n\[!\[Film: [^\n]+\n\n?', '', text)


def with_film(text, path):
    """TEXT, a page that has no "Ask AI" block, with its film at the end of the section of its first example. An
    agent reads a SKILL.md whole, its steps first: there the film is the last thing, for the user."""
    text = strip_film(text)
    if path.endswith('/SKILL.md'):
        return f'{text.rstrip()}\n\n{film_of(path)}\n'
    rows = sections(text)
    first = next(at for at, (_, _, blocks) in enumerate(rows) if blocks)
    return text[:rows[first + 1][1]] + film_of(path) + '\n\n' + text[rows[first + 1][1]:]


def front_film():
    """The name and the row of the film of the front page: exactly one."""
    [(name, film)] = [(name, film) for name, film in RECORD.items() if 'front_page' in film]
    return name, film


def site_words(name):
    return json.loads((ROOT / SITE / name).read_text())


def film_page(name, code):
    """The page of the film NAME on the publisher site, in the language CODE when it exists, else in English."""
    texts, words = site_words(f'films/{name}.json'), site_words('film-words.json')
    lang = code if code in texts else 'en'
    return f"{PUBLISHER}{'' if lang == 'en' else lang.lower() + '/'}{words[lang]['list']['slug']}/{texts[lang]['slug']}/"


def front_block(code):
    """What the front page says of its film in the language CODE: its poster, its title and one sentence.
    The mark that ends it stays on the line of the sentence: alone on a line, it would belong to the next heading."""
    name, film = front_film()
    page, words = film_page(name, code), site_words('film-words.json')[code]
    said = ('' if code in UNSPACED else ' ').join((film['front_page']['sentences'][code], words['captions']))
    return (f'{FRONT_START}\n\n<p align="center">\n  <a href="{page}"><img src="{marked(film["front_page"]["poster"])}" '
            f'alt="{words["home"]}" width="640"></a>\n</p>\n\n**[{words["home"]}]({page})**<br>\n{said}{FRONT_END}\n\n')


def with_front_film(text, code):
    """TEXT, a front page in the language CODE, with its film at the end of the section of its first example."""
    text = re.sub(f'{re.escape(FRONT_START)}.*?{re.escape(FRONT_END)}\n\n', '', text, flags=re.S)
    rows = sections(text)
    first = next(at for at, (_, _, blocks) in enumerate(rows) if blocks)
    # The "Ask AI" block of README.md closes the same section: the film stands before it.
    end = text.find(ACTIONS, rows[first][1], rows[first + 1][1])
    end = rows[first + 1][1] if end < 0 else end
    return text[:end] + front_block(code) + text[end:]


def front_pages():
    """The path of each front page and its language."""
    return {'README.md' if code == 'en' else f'docs/readme/README.{code}.md': code for code, _, _ in LANGUAGES}
