"""The film a package page leads to, one row for each README that has one (stdlib only).

No registry of a package shows a player: crates.io, npm, PyPI, NuGet, pub.dev, Packagist, pkg.go.dev
and JSR keep a picture and a link. A film gives the sentence before the picture, its address on
YouTube, its poster in docs/assets/films/ and the text of the poster. The sentence holds the link
too, for a page that drops the link around a picture. A poster is the thumbnail of the film at
1280x720 with a play button drawn over it, a JPEG of at most 250 KB. Each film has its words on
screen in English and captions in 40 languages on YouTube.

VS Code and its two marketplaces play a film: integrations/vscode/scripts/marketplace-readme.mjs
puts the player in the place of the poster of that page.
"""
import hashlib
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
POSTERS = 'docs/assets/films/'
RAW = 'https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/'
QRSCAN = ('This film installs `qrscan` on Linux with Snap and reads a photo with five codes, in 32 seconds',
          'https://www.youtube.com/watch?v=xjEwnzV0dQE', 'qrscan.jpg',
          'Film: qrscan reads the QR code, the two barcodes, the Data Matrix and the Aztec code of a market table with one command')
FIREFOX = ('This film reads the codes of the pictures on a web page with a right-click in Firefox, in 32 seconds',
           'https://www.youtube.com/watch?v=AQG6EoAth6g', 'firefox.jpg',
           'Film: a right-click on the QR code of a concert poster, and the command Scan this image')
VSCODE = ('This film copies the barcode number of a drink from its photo into a line of code, in 36 seconds',
          'https://www.youtube.com/watch?v=4WcCA1qpAgY', 'vscode.jpg',
          'Film: the bars of the barcode leave a can of soda and become the number 2400482700159 in a line of code')
JOOMLA = ('This film installs the module on a Joomla site and reads five codes in one photo, in 27 seconds',
          'https://www.youtube.com/watch?v=lkBBN72l4_s', 'joomla.jpg',
          'Film: a page of a Joomla site reads the photo of a market table and lists the text of each code')
FILMS = {
    'crates/qrcode-ai-scanner-cli/README.md': QRSCAN,
    'bindings/go/README.md': QRSCAN,
    'bindings/php/README.md': QRSCAN,
    'integrations/agent-plugin/README.md': QRSCAN,
    'integrations/mcp/README.md': QRSCAN,
    'distribution/glama/README.md': QRSCAN,
    'integrations/openclaw/README.md': QRSCAN,
    'integrations/pi/README.md': QRSCAN,
    'integrations/browser-extension/README.md': FIREFOX,
    'integrations/vscode/README.md': VSCODE,
    'integrations/joomla/README.md': JOOMLA,
}


def film_of(path, poster=True):
    """The paragraphs that lead to the film of the README at PATH, or an empty text.

    Without POSTER, the sentence alone: a play button on a page that drops its link opens nothing."""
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
    return (f'{said}\n\n'
            f'[![{words}]({RAW}{POSTERS}{name}?v={mark})]({film})')
