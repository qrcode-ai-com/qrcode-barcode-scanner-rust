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
"""
import hashlib
import json
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
POSTERS = 'docs/assets/films/'
RAW = 'https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/'
RECORD = json.loads((ROOT / 'distribution/readme-films.json').read_text())
FILMS = {page: (film.get('sentences', {}).get(page, film['sentence']), film['film'], f'{name}.jpg', film['poster'])
         for name, film in RECORD.items() for page in film['pages']}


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
    # The mark of the file, so that a page that keeps a copy of a picture fetches a new poster.
    mark = hashlib.sha256((ROOT / POSTERS / name).read_bytes()).hexdigest()[:12]
    source = f'{RAW}{POSTERS}{name}?v={mark}'
    if width:
        return f'{said}\n\n<a href="{film}"><img src="{source}" width="{width}" alt="{words}"></a>'
    return f'{said}\n\n[![{words}]({source})]({film})'
