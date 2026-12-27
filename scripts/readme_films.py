"""The film a package page leads to, one row for each README that has one (stdlib only).

No registry of a package shows a player: crates.io, npm, PyPI, NuGet, pub.dev, Packagist, pkg.go.dev
and JSR keep a picture and a link. A row gives the sentence before the picture, the address of the
film, its poster (a public https picture of this project) and the text of the poster. The sentence
holds the link too, for a page that drops the link around a picture.
"""
import re

RAW = 'https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/'
QRSCAN = ('This film installs `qrscan` on Linux with Snap and reads a photo with five codes, in 32 seconds',
          'https://www.youtube.com/watch?v=xjEwnzV0dQE', RAW + 'snap-store/film.jpg',
          'Film: qrscan reads the QR code, the two barcodes, the Data Matrix and the Aztec code of a market table with one command')
FILMS = {
    'crates/qrcode-ai-scanner-cli/README.md': QRSCAN,
    'bindings/go/README.md': QRSCAN,
    'bindings/php/README.md': QRSCAN,
}


def film_of(path):
    """The paragraphs that lead to the film of the README at PATH, or an empty text."""
    if path not in FILMS:
        return ''
    sentence, film, poster, words = FILMS[path]
    if not re.fullmatch(r'https://www\.youtube\.com/watch\?v=[\w-]{11}', film) or not poster.startswith('https://') or not words:
        raise ValueError('A film needs its YouTube address, a public poster and the text of the poster')
    return f'{sentence}: [watch it on YouTube]({film}).\n\n[![{words}]({poster})]({film})'
