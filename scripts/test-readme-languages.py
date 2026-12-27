#!/usr/bin/env python3
"""Checks the translated front pages, docs/readme/README.CODE.md, against README.md.

    python3 scripts/test-readme-languages.py              # judge the pages
    python3 scripts/test-readme-languages.py --self-test  # one defect at a time, each must be told

What fails:
  languages  a page, or README.md, that does not link every other language, the most read ones in its first
             line and the others in the folded list below, that links itself, or whose names can break in two
  site       a page without one of the eleven QR Code AI pages of its language (the nine of the table and
             the SDK page of each scanner), or with any other page of the site
  own pages  a link to an English page of this project that also exists in the language: the pages of
             qrcode-ai-com.github.io, the Python documentation, the notebook
  film       a page, or README.md, without the poster of its film after its first example, with a poster that
             opens anything but the page of that film in its language, or with a link to a film in another one
  commands   code that neither README.md nor the README of a package shows. A page may read the photographs of
             its language, docs/assets/scenes/CODE/, and then shows the texts their scenes.json states
  comments   a command with a # comment after it, on these pages or on a package page of QUICK_STARTS. The shell of
             a Mac gives the comment to the command: npm, pip and cargo then refuse "#", and V=1.2.3 stays empty
  version    a version README.md does not name, or a page scripts/release-fanout.py would leave behind
  links      a relative link, an anchor or a picture that does not exist, or a picture with an old ?v=
  english    a sentence left in English
  direction  a page of Arabic or Hebrew outside <div dir="rtl">, or a command on it that does not read from
             left to right
  letters    a page of Chinese outside <div lang="...">: a browser would show it with the letters of another country
"""
from __future__ import annotations

import functools
import hashlib
import html
import importlib.util
import json
from pathlib import Path
import posixpath
import re
import sys
import unicodedata
from urllib.parse import unquote

import readme_films
from readme_languages import LANGUAGES, LINE

ROOT = Path(__file__).resolve().parents[1]
FOLDER = 'docs/readme'
SCENES = 'docs/assets/scenes'
SITE_PAGES = 'scripts/site-pages.json'  # the addresses of the site, copied byte for byte
PINS = 'distribution/releases/pins.toml'
RAW = 'https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/'
# What this project publishes in several languages: the start of an address, the folder or file that says which
# languages exist, and how the address of one language goes on.
PUBLISHER = 'https://qrcode-ai-com.github.io/'
OWN = (
    (f'{PUBLISHER}qrcode-barcode-scanner-rust/', 'examples/web-vite/texts/{code}.json', '{folder}/'),
    (PUBLISHER, 'distribution/publisher/pages/{folder}', '{folder}/'),
    ('https://qrcode-barcode-scanner.readthedocs.io/', 'docs/python-site/{folder}', '{folder}/latest/'),
    ('https://qrcode-ai-com.gitbook.io/qrcode-barcode-scanner/languages/', 'docs/readme/README.{code}.md', '{folder}'),
    ('https://colab.research.google.com/github/qrcode-ai-com/qrcode-barcode-scanner-rust/blob/main/examples/notebooks/',
     'examples/notebooks/scan-images.{code}.ipynb', 'scan-images.{code}.ipynb'),
)
SITE = re.compile(r'https?://(?:www\.)?qrcode-ai\.com(?=[/?#]|$)')
RIGHT_TO_LEFT = ('ar', 'he')
# The READMEs that publish a command: the front page, then the page of each package.
PACKAGE_READMES = ('crates/*/README.md', 'bindings/**/README.md', 'integrations/*/README.md',
                   'distribution/**/README.md')

FENCE = re.compile(r'^```(\w*)\n(.*?)\n```$', re.M | re.S)
COMMENTED = re.compile(r'^\s*[^\s#].*\s#(?:\s|$)')
# The pages whose first commands a reader copies as they are.
QUICK_STARTS = ('crates/', 'bindings/dotnet/', 'bindings/flutter/', 'bindings/go/', 'bindings/php/', 'distribution/cli/')
INLINE = re.compile(r'(?<!`)(``?)(?!`)(.+?)(?<!`)\1(?!`)|<code>(.*?)</code>')
MARKDOWN_LINK = re.compile(r'\]\(([^)\s]+)\)')
ATTRIBUTE = re.compile(r'\b(?:href|src|srcset)="([^"]+)"')
ALT = re.compile(r'\balt="([^"]*)"')
PICTURE = re.compile(r'\b(?:[\w-]+|\$page)\.(?:png|jpe?g|webp)\b')
VERSION = re.compile(r'(?<![\w.])\d+\.\d+\.\d+(?![\w.]*\d)')
# One of the first words, or two of the others, say that a sentence is English. No page needs them:
# names of products are links or code, and the words that another language also has are left out.
ENGLISH = frozenset('the and with your you this that from which when what how are its their every'.split())
ENGLISH_PAIR = frozenset('is it of for not to each has have does can by or be only one all any read install '
                         'files library command license'.split())
# Words of the two lists that are also words of the language.
SHARED = {'nl': {'is', 'of'}, 'af': {'is', 'of'}, 'hu': {'is', 'be'}, 'ro': {'are'}}


def path_of(code):
    return 'README.md' if code == 'en' else f'{FOLDER}/README.{code}.md'


def load():
    """The texts the checks read, by path. Pictures and other files are looked up on disk."""
    texts = {path_of(code): (ROOT / path_of(code)).read_text() for code, _, _ in LANGUAGES
             if (ROOT / path_of(code)).is_file()}
    for pattern in PACKAGE_READMES:
        for path in ROOT.glob(pattern):
            if 'node_modules' not in path.parts:
                texts[path.relative_to(ROOT).as_posix()] = path.read_text()
    for path in (SITE_PAGES, PINS):
        texts[path] = (ROOT / path).read_text()
    return texts


def addresses(text):
    """Every address a page links or shows, code left out."""
    text = INLINE.sub('', FENCE.sub('', text))
    return MARKDOWN_LINK.findall(text) + ATTRIBUTE.findall(text)


def plain(code):
    """Code without its spacing. The name of the picture it reads is the choice of the page."""
    return ' '.join(PICTURE.sub('PICTURE', code).split())


def code_lines(block):
    """The lines of a code block, a continued line with its next one, without comments, which a page may translate."""
    lines = (re.sub(r'\s+(?:#|//)\s.*$', '', line) for line in re.sub(r'\\\n', ' ', block).split('\n'))
    return [plain(line) for line in lines if line.strip()]


def slugs(text):
    """The anchors GitHub gives to the headings of a Markdown text."""
    found = {}
    for heading in re.findall(r'^#{1,6} +(.+?) *#*$', FENCE.sub('', text), re.M):
        heading = re.sub(r'!?\[([^\]]*)\]\([^)]*\)', r'\1', re.sub(r'<[^>]+>', '', heading)).lower()
        slug = ''.join(c for c in heading if c in ' -_' or unicodedata.category(c)[0] in 'LMN').replace(' ', '-')
        count = found.get(slug)
        found[slug] = 0 if count is None else count + 1
        if count is not None:
            slug = f'{slug}-{count + 1}'
            found[slug] = 0
    return set(found)


def languages_of(code):
    """The languages a page names, as two lists of (code, name): its first line, then the folded list. A page
    whose own language is folded names it first in the line, or its reader would not see where he is."""
    rows = [(other, name) for other, name, _ in LANGUAGES]
    line, folded = rows[:LINE], rows[LINE:]
    own = [row for row in folded if row[0] == code]
    return own + line, [row for row in folded if row not in own]


def check_languages(code, text):
    top = re.match(r'<p align="center">\n(.*?)\n</p>\n\n<details align="center">\n<summary>[^<\n]+</summary>\n'
                   r'<p align="center">\n(.*?)\n</p>\n</details>\n\n', text, re.S)
    if not top:
        return ['the page does not open with a line of languages and the folded list of the others']
    folder, problems = posixpath.dirname(path_of(code)), []
    for part, shown, languages in zip(('the first line', 'the folded list'), top.groups(), languages_of(code)):
        expected = [f'<b>{name}</b>' if other == code else
                    f'<a href="{posixpath.relpath(path_of(other), folder or ".")}">{name}</a>'
                    for other, name in languages]
        # A name stays on one line: &nbsp; for its spaces, &NoBreak; between the characters of Chinese, Japanese
        # and Korean.
        found = shown.strip().replace('&nbsp;', ' ').replace('&NoBreak;', '').split(' · ')
        loose = [name for _, name in languages if ' ' in name and f'>{name}<' in shown or
                 name[0] > '\u3000' and f">{'&NoBreak;'.join(name)}<" not in shown]
        problems += [f'{part} lacks {language}' for language in expected if language not in found]
        problems += [f'{part} has {language}, which is not expected' for language in found if language not in expected]
        problems += [f'{part} can break inside {name}' for name in loose]
        if not problems and found != expected:
            problems.append(f'{part} is not in the order of LANGUAGES')
    return problems


def check_site(site, text, texts):
    table = json.loads(texts[SITE_PAGES])
    pages = table['languages'][site]
    linked = [address for address in addresses(text) if SITE.match(address)]
    if len(pages) != 9:
        return [f'{SITE_PAGES} gives {len(pages)} pages for {site}, not 9']
    if 'sdk' not in table['under_each_scanner']['in_every_language']:
        return [f'{SITE_PAGES} no longer gives an SDK page in every language']
    pages = {**pages, 'qr_sdk': pages['qr_scanner'] + '/sdk', 'bc_sdk': pages['bc_scanner'] + '/sdk'}
    return [f'no link to the {name} page, {page}' for name, page in pages.items() if page not in linked] + \
           [f'{address} is not one of the eleven pages of {site}' for address in linked if address not in pages.values()]


@functools.lru_cache
def check_own(code, text):
    """An address of OWN belongs to its first line that fits: the demo is also under the address of the publisher site."""
    problems, names = [], {'code': code, 'folder': code.lower()}
    for address in addresses(text):
        start, exists, rest = next((one for one in OWN if address.startswith(one[0])), ('', '', ''))
        if start and (ROOT / exists.format(**names)).exists() and not address.startswith(start + rest.format(**names)):
            problems.append(f'{address} is the page of another language: {start}{rest.format(**names)} exists')
    return problems


@functools.lru_cache
def film_pages(code):
    """The page of each film of the publisher site in the language CODE, or in English while it waits for it."""
    return {name: readme_films.film_page(name, code) for name in json.loads((ROOT / 'distribution/publisher/site.json').read_text())['films']}


def check_film(code, text):
    own = film_pages(code)
    wanted = own[readme_films.front_film()[0]]
    posters = [match[1] for match in re.finditer(r'<a href="([^"]+)"><img src="[^"]*/docs/assets/films/[^"]+"', FENCE.sub('', text))]
    problems = [] if posters else ['no poster leads to its film: run scripts/build-readme-actions.py']
    problems += [f'the poster opens {page}, not {wanted}' for page in posters if page != wanted]
    problems += ['the film stands before the first example'] if posters and text.index(posters[0]) < text.index('```') else []
    others = {page for other, _, _ in LANGUAGES for page in film_pages(other).values()} - set(own.values())
    return problems + [f'{address} is a film in another language' for address in addresses(text) if address in others]


def published(sources):
    """The code blocks of the English READMEs, and their whole text, both as plain code."""
    return ([code_lines(block) for body in sources for _, block in FENCE.findall(body)],
            '\n'.join(plain(html.unescape(body)) for body in sources))


@functools.lru_cache
def scenes(folder=''):
    """The texts of the codes of each photograph: name -> format -> text. The folder of a language may not exist."""
    path = ROOT / SCENES / folder / 'scenes.json'
    return {scene['name']: {code['symbology']: code['text'] for code in scene['codes']}
            for scene in json.loads(path.read_text())['scenes']} if path.is_file() else {}


def check_commands(code, text, texts):
    own, english = scenes(code.lower()), scenes()
    text = text.replace(f'{SCENES}/{code.lower()}/', f'{SCENES}/') if own else text
    said = {plain(one) for codes in own.values() for one in codes.values()}

    def as_english(lines, name):
        for symbology, one in own[name].items():
            lines = [f'{symbology} {plain(english[name][symbology])}' if line == f'{symbology} {plain(one)}' else line
                     for line in lines]
        return lines

    blocks, shown = published(tuple(body for path, body in texts.items()
                                    if path.endswith('README.md') and not path.startswith(FOLDER)))
    problems = []
    for language, block in FENCE.findall(text):
        lines = code_lines(block)
        # A shell block is a list of commands, each of them known. Any other block is known whole.
        for part in ([line] for line in lines) if language in ('sh', 'powershell') else [lines]:
            same = [part] + [as_english(part, name) for name in own if language == 'text']
            if not any(one == known[at:at + len(one)] for one in same for known in blocks for at in range(len(known))):
                problems.append(f'no README shows this code: {part[0]!r}')
    for _, tick, tag in INLINE.findall(FENCE.sub('', text)):
        one = plain(html.unescape(tick or tag))
        if one not in shown and one not in said:
            problems.append(f'no README shows `{html.unescape(tick or tag)}`')
    return problems


def check_comments(text):
    return [f'a comment follows this command: {line.strip()!r}' for language, block in FENCE.findall(text)
            if language in ('sh', 'bash') for line in block.splitlines() if COMMENTED.search(line)]


def check_version(path, text, texts, rules):
    problems = [f'version {version} is not in README.md' for version in sorted(set(VERSION.findall(text)))
                if version not in VERSION.findall(texts['README.md'])]
    if not VERSION.search(text):
        problems.append('names no version')
    claims = [rule for rule, _ in rules.of_file(path)]
    if [(rule['kind'], rule['label']) for rule in claims] != [('engine', 'engine')]:
        problems.append(f'{PINS} does not move its version with the published engine')
    return problems


def check_links(path, text, texts):
    problems, folder = [], posixpath.dirname(path)
    for address in addresses(text):
        if address.startswith(RAW):
            file, _, query = address[len(RAW):].partition('?')
            if not (ROOT / unquote(file)).is_file():
                problems.append(f'{file} does not exist')
            elif query != 'v=' + hashlib.sha256((ROOT / unquote(file)).read_bytes()).hexdigest()[:12]:
                problems.append(f'{file} is linked with an old or missing ?v=')
            continue
        if re.match(r'[a-z][a-z+.-]*:', address):
            continue
        file, _, anchor = address.partition('#')
        target = posixpath.normpath(posixpath.join(folder, unquote(file))) if file else path
        if target not in texts and not (ROOT / target).exists():
            problems.append(f'{address} does not exist')
        elif anchor and unquote(anchor) not in slugs(texts.get(target) or (ROOT / target).read_text()):
            problems.append(f'{address} names a heading that does not exist')
    return problems


def sentences(text):
    """What a reader reads: prose, headings, cells and the texts of pictures, without code or addresses."""
    text = INLINE.sub(' ', FENCE.sub('\n', text))
    text = '\n'.join([*ALT.findall(text), re.sub(r'<br>|</p>|</td>', '\n', text)])
    text = re.sub(r'<[^>]*>', '', MARKDOWN_LINK.sub(' ', text))
    parts = re.split(r'\n|\||[ \xa0]· |(?<=[.!?:。])\s+', html.unescape(text))
    return [' '.join(part.split()) for part in parts if part.strip()]


def check_english(code, text, texts):
    # A list of formats is the same in every language: a shared line needs a common word to count.
    english = {part for part in sentences(texts['README.md']) if re.search(r' [a-z]{3,}', part)}
    english -= {name for _, name, _ in LANGUAGES}
    problems = []
    for part in sentences(text):
        words = set(re.findall(r'(?<!\w)[a-z]+(?![\w’\'])', part.lower())) - SHARED.get(code, set())
        if part in english or words & ENGLISH or len(words & ENGLISH_PAIR) > 1:
            problems.append(f'still English: {part[:90]!r}')
    return problems


def check_block(attributes, text):
    """Everything after the picture of the top is in one block, which gives the language to the browser."""
    whole = re.search(rf'</p>\n\n<div {re.escape(attributes)}>\n\n# .*\n\n</div>\n\Z', text, re.S)
    return [] if whole else [f'the text from the title to the end is not inside <div {attributes}>']


def check_direction(code, text):
    """GitHub reads each paragraph by its first letter. The block turns the page, tables and lists included; code
    and names that begin or end with a sign, such as C#, are turned back, or the sign lands on the wrong side."""
    told = check_block(f'dir="rtl" lang="{code}"', text)
    told += [f'the heading {heading!r} begins with a letter of another script' for heading in
             re.findall(r'^#+ (.*)', FENCE.sub('', text), re.M) if unicodedata.bidirectional(heading[0]) not in ('AL', 'R')]
    if len(FENCE.findall(text)) != len(re.findall(r'<div dir="ltr">\n\n```\w*\n(?:(?!```).)*\n```\n\n</div>', text, re.S)):
        told.append('a block of code is not inside <div dir="ltr">')
    prose = FENCE.sub('', text)
    signs = [match for match in INLINE.finditer(prose) if not re.fullmatch(r'\w.*\w|\w', match[2] or match[3])]
    signs += re.finditer(r'(?<!\w)(?:C#|\.NET\b)', INLINE.sub(lambda match: '-' * len(match[0]), prose))
    return told + [f'{match[0]} is not inside <span dir="ltr">' for match in signs
                   if not prose[:match.start()].endswith('<span dir="ltr">')]


@functools.lru_cache
def release_rules(pins):
    spec = importlib.util.spec_from_file_location('release_fanout', ROOT / 'scripts/release-fanout.py')
    module = importlib.util.module_from_spec(spec)
    sys.modules['release_fanout'] = module
    spec.loader.exec_module(module)
    return module.Rules(pins)


def problems(texts, only=None):
    """What is wrong with the pages, or with the one page named."""
    rules, found = release_rules(texts[PINS]), []
    for code, _, site in LANGUAGES:
        if only not in (None, code):
            continue
        path = path_of(code)
        text = texts.get(path)
        if text is None:
            found.append(f'{path}: does not exist')
            continue
        told = check_languages(code, text) + check_comments(text) + check_film(code, text)
        if site:
            told += check_site(site, text, texts) + check_commands(code, text, texts) + check_links(path, text, texts)
            told += check_own(code, text)
            told += check_version(path, text, texts, rules) + check_english(code, text, texts)
            told += check_direction(code, text) if code in RIGHT_TO_LEFT else []
            told += check_block(f'lang="{code}"', text) if code.startswith('zh') else []
        found += [f'{path}: {problem}' for problem in told]
    if only is None:
        found += [f'{path}: {problem}' for path, text in texts.items() if path.startswith(QUICK_STARTS)
                  for problem in check_comments(text)]
    return found


def self_test():
    """The pages as they are pass; each defect below is told, on its page and in these words."""
    good = load()
    failures = [f'before any defect: {problem}' for problem in problems(good)]
    french, italian, polish, arabic, hebrew = map(path_of, ('fr', 'it', 'pl', 'ar', 'he'))
    sites = json.loads(good[SITE_PAGES])['languages']
    quick = 'qrscan parcel.jpg --plain'
    films = {code: readme_films.film_page(readme_films.front_film()[0], code) for code, _, _ in LANGUAGES}
    cases = (
        ('README.md forgets a language', 'README.md', '<a href="docs/readme/README.pl.md">Polski</a>', 'Polski',
         'README.md: the folded list lacks <a href="docs/readme/README.pl.md">'),
        ('a page hides its own name in the folded list', polish, '<b>Polski</b>&nbsp;· ', '',
         'the first line lacks <b>Polski</b>'),
        ('two names change places', french, '<a href="README.de.md">Deutsch</a>&nbsp;· <a href="README.es.md">Español</a>',
         '<a href="README.es.md">Español</a>&nbsp;· <a href="README.de.md">Deutsch</a>', 'is not in the order'),
        ('a page without the folded list', french, '<details align="center">', '<details>', 'does not open with a line'),
        ('the folded list in English', polish, '<summary>Więcej języków', '<summary>More languages', 'still English'),
        ('a page forgets a language', french, '<a href="README.de.md">Deutsch</a>&nbsp;· ', '', 'the first line lacks'),
        ('a name on two lines', french, '한&NoBreak;국&NoBreak;어', '한국어', 'can break inside 한국어'),
        ('a page links itself', italian, '<b>Italiano</b>', '<a href="README.it.md">Italiano</a>',
         'which is not expected'),
        ('a page of the site is missing', french, f'({sites["fr-FR"]["bc_app"]})', '(../SCORING.md)',
         'no link to the bc_app page'),
        ('a page of another language', french, f'({sites["fr-FR"]["qr_guides"]})', f'({sites["en-US"]["qr_guides"]})',
         'is not one of the eleven pages of fr-FR'),
        ('the SDK page of another language', italian, f'({sites["it-IT"]["qr_scanner"]}/sdk)',
         f'({sites["en-US"]["qr_scanner"]}/sdk)', 'is not one of the eleven pages of it-IT'),
        ('the English page of the publisher site', french, 'https://qrcode-ai-com.github.io/fr/', 'https://qrcode-ai-com.github.io/',
         'is the page of another language: https://qrcode-ai-com.github.io/fr/ exists'),
        ('the demo in English', polish, 'qrcode-barcode-scanner-rust/pl/', 'qrcode-barcode-scanner-rust/',
         'is the page of another language'),
        ('the English Python documentation', italian, 'readthedocs.io/it/', 'readthedocs.io/en/',
         'is the page of another language: https://qrcode-barcode-scanner.readthedocs.io/it/latest/ exists'),
        ('the English notebook', french, 'scan-images.fr.ipynb', 'scan-images.ipynb', 'is the page of another language'),
        ('README.md without its film', 'README.md', '/docs/assets/films/front-page.jpg', '/docs/assets/front-page.jpg',
         'README.md: no poster leads to its film'),
        ('README.md with a French film', 'README.md', f'({films["en"]})', f'({films["fr"]})', 'is a film in another language'),
        ('a poster that opens the English film', polish, f'<a href="{films["pl"]}">', f'<a href="{films["en"]}">',
         f'the poster opens {films["en"]}, not {films["pl"]}'),
        ('a poster that opens YouTube', arabic, f'<a href="{films["ar"]}">', '<a href="https://www.youtube.com/watch?v=QmjS2ZhX_DE">',
         'the poster opens https://www.youtube.com/'),
        ('the link of a German film', french, f'({films["fr"]})', f'({films["de"]})', 'is a film in another language'),
        ('a command of its own', french, quick, 'qrscan --all parcel.jpg --plain', 'no README shows this code'),
        ('a comment after a command', french, 'pip install qrcode-barcode-scanner\n',
         'pip install qrcode-barcode-scanner  # Python\n', 'a comment follows this command'),
        ('a comment on a package page', 'bindings/go/README.md', '\nV=', '\nV=1.2.3 # the newest\nV=',
         'bindings/go/README.md: a comment follows this command'),
        ('a command in a sentence', italian, '`qrscan parcel.jpg --pretty`', '`qrscan parcel.jpg --nice`',
         'no README shows `qrscan parcel.jpg --nice`'),
        ('another version', italian, re.search(r'è la (\d+\.\d+\.\d+)', good.get(italian, 'è la 0.0.0'))[0], 'è la 0.0.9',
         'version 0.0.9 is not in README.md'),
        ('a page the release leaves behind', PINS, '  "docs/readme/*.md",\n', '',
         'does not move its version'),
        ('a dead link', french, '(../SCORING.md)', '(../SCORES.md)', '../SCORES.md does not exist'),
        ('a dead anchor', french, '(#installation)', '(#installer)', '#installer names a heading'),
        ('a dead picture', italian, 'src="../assets/scenes/drink.jpg"', 'src="../assets/scenes/drinks.jpg"',
         'drinks.jpg does not exist'),
        ('an old picture', french, 'light.webp?v=', 'light.webp?v=0', 'old or missing ?v='),
        ('a sentence in English', italian, '\n## Installazione\n',
         '\nInstall one package and read every code in the image.\n\n## Installazione\n', 'still English'),
        ('the text of another photograph', french, '<code>CAGETTE-07</code>', '<code>KISTE-07</code>', 'no README shows `KISTE-07`'),
        ('the output of another photograph', french, 'qr_code\thttps://qrcode-ai.com/fr-FR', 'qr_code\thttps://qrcode-ai.com/de-DE',
         'no README shows this code'),
        ('a picture described in English', french, 'alt="Un colis vert', 'alt="A yellow parcel with a label. Un colis',
         'still English'),
        ('a page that reads from the left', arabic, '<div dir="rtl" lang="ar">\n\n# ', '# ', 'is not inside <div dir="rtl" lang="ar">'),
        ('a heading that reads from the left', arabic, '### لغة Rust', '### Rust', "the heading 'Rust' begins"),
        ('a block of code from the right', arabic, '<div dir="ltr">\n\n```sh', '<div>\n\n```sh', 'is not inside <div dir="ltr">'),
        ('an option from the right', arabic, '<span dir="ltr">`--budget-ms 0`', '<span>`--budget-ms 0`',
         '`--budget-ms 0` is not inside <span dir="ltr">'),
        ('Chinese without its language', path_of('zh-TW'), '<div lang="zh-TW">', '<div>', 'is not inside <div lang="zh-TW">'),
        ('Hebrew that reads from the left', hebrew, '<div dir="rtl" lang="he">\n\n# ', '# ',
         'is not inside <div dir="rtl" lang="he">'),
        ('an option in Hebrew from the right', hebrew, '<span dir="ltr">`--budget-ms 0`', '<span>`--budget-ms 0`',
         '`--budget-ms 0` is not inside <span dir="ltr">'),
        ('a name with a sign', arabic, '<span dir="ltr">C#', '<span>C#', 'C# is not inside <span dir="ltr">'),
    )
    count = len(cases) + 1
    for name, path, old, new, expected in cases:
        texts = dict(good)
        if texts.get(path, '').count(old) < 1:
            failures.append(f'{name}: {path} no longer holds {old!r}, so this defect tests nothing')
            continue
        texts[path] = texts[path].replace(old, new, 1)
        only = next((code for code, _, _ in LANGUAGES if path_of(code) == path), None)
        told = [problem for problem in problems(texts, only) if expected in problem]
        if not told:
            failures.append(f'{name}: not told')
    for code, _, site in LANGUAGES[1:]:
        path = path_of(code)
        text, page, sdk = good.get(path, ''), sites[site]['bc_guides'], sites[site]['bc_scanner'] + '/sdk'
        for name, defect, expected in (
                ('a sentence in English', text.replace('\n## ', '\nRead every code in the image.\n\n## ', 1), 'still English'),
                ('a page of the site is missing', text.replace(f']({page})', '](../SCORING.md)'), f'bc_guides page, {page}'),
                ('the SDK page is missing', text.replace(f']({sdk})', '](../SCORING.md)'), f'bc_sdk page, {sdk}'),
                ('a command of its own', text.replace('pip install', 'pip download', 1), 'no README shows this code')):
            count += 1
            if not any(expected in problem for problem in problems({**good, path: defect}, code)):
                failures.append(f'{path}, {name}: not told')
    texts = dict(good)
    texts.pop(french, None)
    if f'{french}: does not exist' not in problems(texts):
        failures.append('a missing page: not told')
    return failures, count


def main():
    if sys.argv[1:] == ['--self-test']:
        failures, count = self_test()
        print('\n'.join(failures) or f'readme languages self-test: {count} defects told')
    elif sys.argv[1:]:
        raise SystemExit(__doc__)
    else:
        failures = problems(load())
        print('\n'.join(failures) or f'readme languages: README.md and {len(LANGUAGES) - 1} translated pages agree')
    return 1 if failures else 0


if __name__ == '__main__':
    raise SystemExit(main())
