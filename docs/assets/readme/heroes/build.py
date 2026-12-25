#!/usr/bin/env python3
"""Draws the still banner of each translated front page: scanner-hero-CODE-light.webp and -dark.webp.

    python build.py --kit KIT --landing LANDING --marks MARKS --scenes SCENES --words SOURCES --work WORK
                    --playwright PACKAGE_JSON --chrome CHROME --scanner qrscan [fr ja ...]

The design is the one of docs/assets/brand/scanner-hero-*, kept outside this repository:
  KIT      the program that draws the English banner (build.mjs, assets.mjs)
  LANDING  the QR Code AI website, for its fonts, its ribbon and its logo
  MARKS    the folder of the platform marks
  SCENES   the translated photographs, one folder for each language, with their scenes.json
  SOURCES  what makes the photographs: painted backgrounds, label pages, fonts, compositor
This program changes the words and the concert photograph, which is the one of the country. The words are in words.json.
Nothing is painted again: the drink and the boarding pass get their label in the language, printed on the same
background. A letter that no font of the program holds stops it. Every banner is read again with the scanner after
compression, and the program fails when one of its three codes does not come back.

Needs Node, numpy, opencv-python-headless, Pillow, fonttools with brotli, and pngquant.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

from fontTools.ttLib import TTFont
from PIL import Image

HERE = Path(__file__).resolve().parent
REPOSITORY = HERE.parents[3]
WORDS = json.loads((HERE / 'words.json').read_text())
SITE = {'pt-BR': 'pt_BR', 'zh-CN': 'zh_CN', 'zh-TW': 'zh_TW'}  # the folder of a language among the photographs
RIGHT_TO_LEFT = ('ar', 'he')
# The fonts of the English banner hold the Latin letters. Another script takes one file of SOURCES/fonts/world for the
# title, the sentence and the row of names, with the size of the title; then the font its labels take.
FACES = {
    'ar': ('Cairo.ttf', 'Cairo', 50),
    'he': ('Rubik.ttf', 'Rubik', 52),
    'hi': ('AnekDevanagari.ttf', 'Anek Devanagari', 54),
    'ta': ('AnekTamil.ttf', 'Anek Tamil', 48),
    'th': ('NotoSansThai.ttf', 'Noto Sans Thai', 46),
    'ko': ('hero-ko.woff2', 'Hero', 46),
    'zh-CN': ('hero-zh-CN.woff2', 'Hero', 50),
    'zh-TW': ('hero-zh-TW.woff2', 'Hero', 50),
    'el': ('Commissioner.ttf', 'Commissioner', 52),
    'vi': ('Commissioner.ttf', 'Bricolage Grotesque', 50),
    'bg': ('Commissioner.ttf', 'Onest', 50),
    'ru': ('Commissioner.ttf', 'Onest', 50),
    'uk': ('Commissioner.ttf', 'Onest', 50),
}
LETTERS = 'JetBrainsMono.ttf'  # the row of names, where Geist Mono lacks a letter of the language
LIMIT = 150_000
WIDTH = 1920
PASS = ('Boarding pass', 'Flight', 'Boarding', 'Gate', 'Seat', 'Window')
CAN = 'Blood<br>orange<br>soda'


def run(*command, **options):
    return subprocess.run([str(part) for part in command], check=True, **options)


def swap(text, old, new):
    if text.count(old) != 1:
        raise SystemExit(f'{old!r} is there {text.count(old)} times, not once')
    return text.replace(old, new)


def label_style(language):
    """The rules a language adds to the labels: its font, and its side."""
    if language in ('de', 'es', 'fr', 'it', 'pt-BR'):
        return ''
    second = 'Noto Sans JP' if language == 'ja' else FACES.get(language, (0, 'Bricolage Grotesque'))[1]
    own = f"@font-face{{font-family:'Hero';font-weight:100 900;src:url(../fonts/world/{FACES[language][0]})}}" \
        if second == 'Hero' else ''
    side = '.what{direction:rtl;text-align:right;width:156px}.bp,.k,.sn span{direction:rtl}' \
        if language in RIGHT_TO_LEFT else ''
    loose = '.what,.bp,.k,.sn span{letter-spacing:0!important}' if language in FACES else ''
    world = '' if language == 'ja' else '<link rel="stylesheet" href="../fonts/world.css">'
    return f"{world}<style>{own}body,.name,.what,.vol,.bp,.k,.sn span{{font-family:'Bricolage Grotesque','{second}'}}" \
           f".name{{font-family:'Bagel Fat One'}}{side}{loose}</style>"


def labels(folder, words, language):
    """Puts the words of the language on the label of the can and on the boarding pass."""
    style = label_style(language)
    can = folder / 'labels/drink.html'
    text = swap(can.read_text(), CAN, words['can'])
    longest = max(len(line) for line in words['can'].split('<br>'))
    size = 28 if longest > 10 else 31 if longest > 8 else 35 if longest > 7 else 40
    can.write_text(swap(text, '.what{position:absolute;left:411px;top:292px;font-size:40px',
                        f'.what{{position:absolute;left:411px;top:292px;font-size:{size}px') + style)
    card = folder / 'labels/boarding.html'
    text = card.read_text()
    text = swap(text, '.bp{position:absolute;left:706px;width:360px', '.bp{position:absolute;left:506px;width:560px')
    for old, new in zip(PASS, words['pass']):
        text = swap(text, f'>{old}<', f'>{new}<')
    if len(words['pass'][5]) > 7:
        text = swap(text, '.sn span{font-size:38px', '.sn span{font-size:33px')
    card.write_text(text + style)


def scan(scanner, path):
    out = subprocess.run([scanner, '--budget-ms', '0', str(path)], capture_output=True, text=True).stdout
    return [(d['symbology'], d['content']['text']) for d in json.loads(out)['detections']]


def photographs(options, language, words, work):
    """The three photographs of a banner, with the record the banner program reads."""
    sources = work / 'sources'
    shutil.rmtree(sources, ignore_errors=True)
    shutil.copytree(options.words, sources)
    labels(sources, words, language)
    folder = work / 'fixtures/docs/assets/scenes'
    folder.mkdir(parents=True, exist_ok=True)
    book = {one['name']: one for one in json.loads(
        (REPOSITORY / 'docs/assets/scenes/scenes.json').read_text())['scenes']}
    entries = []
    for name in ('drink', 'boarding'):
        page = sources / f'labels/{name}.html'
        width, height = re.search(r'body\{[^}]*?width:(\d+)px;height:(\d+)px', page.read_text()).groups()
        # label2.mjs stops at a letter that comes from a font of the system
        run('node', sources / 'tools/label2.mjs', options.playwright, page, width, height,
            work / f'{name}-label.png', sources / 'words/en.json', name, sources / 'codes')
        run(sys.executable, sources / f'tools/{name}.py', work, stdout=subprocess.DEVNULL)
        picture = folder / f'{name}.jpg'
        Image.open(work / f'{name}.png').convert('RGB').save(picture, quality=93, subsampling=0)
        entry = book[name]
        expected = [(code['symbology'], code['text']) for code in entry['codes']]
        if scan(options.scanner, picture) != expected:
            raise SystemExit(f'{language} {name}: the photograph does not give {expected}')
        entries.append(entry)
    translated = options.scenes / SITE.get(language, language)
    entry = next(one for one in json.loads((translated / 'scenes.json').read_text())['scenes']
                 if one['name'] == 'concert')
    shutil.copy(translated / entry['image']['file'], folder / 'concert.jpg')
    entries.append(entry)
    for entry in entries:
        entry['image']['file'] = f'{entry["name"]}.jpg'
        entry['image']['sha256'] = hashlib.sha256((folder / entry['image']['file']).read_bytes()).hexdigest()
    (folder / 'scenes.json').write_text(json.dumps({'scenes': entries}, ensure_ascii=False))
    return work / 'fixtures', [(code['symbology'], code['text']) for entry in entries for code in entry['codes']]


def poster(options, language):
    """The part of the concert photograph the banner shows: the poster of a country hangs elsewhere on its wall,
    so the frame of the English banner moves with the QR code and stays inside the photograph."""
    def middle(book):
        entry = next(one for one in json.loads(book.read_text())['scenes'] if one['name'] == 'concert')
        points = entry['codes'][0]['geometry']['points']
        return [(min(p[axis] for p in points) + max(p[axis] for p in points)) / 2 for axis in 'xy']
    english = middle(REPOSITORY / 'docs/assets/scenes/scenes.json')
    own = middle(options.scenes / SITE.get(language, language) / 'scenes.json')
    return min(max(0, round(190 + own[0] - english[0])), 1500 - 799), min(298, round(298 + own[1] - english[1]))


def holds(path, text):
    """Whether a font file has every letter of a text."""
    letters = TTFont(path).getBestCmap()
    return not [one for one in text if not one.isspace() and ord(one) not in letters]


def script(options, language, words, work):
    """The rules of a language the fonts of the English banner cannot write whole, and the files they name."""
    world, fixtures = options.words / 'fonts/world', work / 'fixtures'
    fonts = options.landing / 'assets/fonts'
    names = words['browser'] + words['engine']
    names += names.upper()
    if language not in FACES:
        for file, text in (('twk-issey/TWKIssey-Regular.woff2', words['title']), ('Regular.woff2', words['lead'])):
            if not holds(fonts / file, text):
                raise SystemExit(f'{language}: {file} lacks a letter of {text!r}')
        if holds(fonts / 'geist-mono/GeistMono-latin.woff2', names):
            return ''
        if not holds(world / LETTERS, names):
            raise SystemExit(f'{language}: {LETTERS} lacks a letter of {names!r}')
        shutil.copy(world / LETTERS, fixtures / 'names.ttf')
        return ('\n@font-face { font-family: "Names"; font-weight: 100 800; src: url("/fixtures/names.ttf"); }'
                '\n.hero .marks .mono { font-family: "Names"; }')
    file, _, size = FACES[language]
    if not holds(world / file, words['title'] + words['lead'] + names):
        raise SystemExit(f'{language}: {file} lacks a letter')
    shutil.copy(world / file, fixtures / f'own{Path(file).suffix}')
    flared = file == 'Commissioner.ttf'
    title = '300 %dpx/1.2 "Own"; font-variation-settings: "FLAR" 100, "VOLM" 100; letter-spacing: -0.02em' % size \
        if flared else '400 %dpx/1.3 "Own"; letter-spacing: 0' % size
    own = f'/fixtures/own{Path(file).suffix}'
    rules = [f'@font-face {{ font-family: "Own"; font-weight: 100 900; src: url("{own}"); }}',
             f'.hero .editorial {{ margin-top: {24 if flared else 20}px; font: {title}; white-space: nowrap; }}',
             '.hero .lead { font-family: "Own"; }']
    if flared:
        shutil.copy(world / LETTERS, fixtures / 'names.ttf')
        rules += ['@font-face { font-family: "Names"; font-weight: 100 800; src: url("/fixtures/names.ttf"); }',
                  '.hero .marks .mono { font-family: "Names"; }']
    else:
        rules.append('.hero .marks .mono { font-family: "Geist Mono", "Own"; '
                     'letter-spacing: 0.02em; font-size: 12px; }')
    if language in RIGHT_TO_LEFT:
        rules.append('.hero .editorial, .hero .lead, .hero .marks, .hero .deck, .hero .shot .read { direction: rtl; }')
        rules.append('.hero .shot .read code, .hero .shot .read i { direction: ltr; }')
    if language in ('ar', 'hi', 'ta', 'th'):
        rules.append('.hero .marks .mono { letter-spacing: 0; font-size: 12.5px; }')
    return '\n' + '\n'.join(rules)


def kit(options, language, words, work):
    """The banner program, with the title, the sentence and the labels of the language."""
    folder = work / 'kit'
    shutil.rmtree(folder, ignore_errors=True)
    shutil.copytree(options.kit, folder)
    source = folder / 'assets.mjs'
    text = source.read_text()
    text = swap(text, "title: 'QR codes. Barcodes. One Rust engine.'", f'title: {json.dumps(words["title"])}')
    text = swap(text, "lead: 'Decode images and camera frames. Inspect the quality of a QR design.'",
                f'lead: {json.dumps(words["lead"])}')
    text = swap(text, "{ mark: 'lang:javascript-typescript', label: 'Browser' },\n  { mark: 'lang:python'",
                f"{{ mark: 'lang:javascript-typescript', label: {json.dumps(words['browser'])} }},\n"
                "  { mark: 'lang:python'")
    text = swap(text, '${tile.label} · engine', f'${{tile.label}} · {words["engine"]}')
    text = swap(text, "shots: [{ scene: 'concert', x: 190, y: 298, w: 799",
                "shots: [{ scene: 'concert', x: %d, y: %d, w: 799" % poster(options, language))
    size = 56 if len(words['title']) < 42 else 52
    style = f'.hero .editorial {{ margin-top: 28px; font-size: {size}px; white-space: nowrap; }}'
    if language == 'ja':
        shutil.copy(options.words / 'fonts/NotoSansJP-normal-100-900.woff2', work / 'fixtures/noto.woff2')
        style = ('@font-face { font-family: "Noto Sans JP"; font-weight: 100 900; '
                 'src: url("/fixtures/noto.woff2") format("woff2"); }\n'
                 '.hero .editorial { margin-top: 30px; font: 400 42px/1.3 "Noto Sans JP"; letter-spacing: 0;'
                 ' white-space: nowrap; }\n.hero .lead { font-family: "Noto Sans JP"; }\n'
                 '.hero .marks .mono { font-family: "Geist Mono", "Noto Sans JP"; }')
    text = swap(text, '<div class="marks">', f'<div class="marks" lang="{language}">')
    text = swap(text, '.hero .editorial { margin-top: 28px; font-size: 56px; }', style)
    # After the rules of the banner, so that a rule of the same weight wins.
    text = swap(text, "${shotCss('.hero')}\n", "${shotCss('.hero')}\n" + script(options, language, words, work) + '\n')
    source.write_text(text)
    return folder


def compress(picture, target, scanner, expected):
    """The best quality under the limit where the scanner reads the three codes and nothing else, at one and a half
    times the size a front page shows."""
    image = Image.open(picture).convert('RGBA')
    image = image.resize((WIDTH, round(image.height * WIDTH / image.width)), Image.LANCZOS)
    for quality in range(92, 58, -2):
        image.save(target, quality=quality, method=6, alpha_quality=90)
        if target.stat().st_size <= LIMIT and sorted(scan(scanner, target)) == sorted(expected):
            return quality
    raise SystemExit(f'{target.name}: no quality gives {expected} under {LIMIT} bytes')


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    for name in ('kit', 'landing', 'marks', 'scenes', 'words', 'work', 'playwright', 'chrome', 'scanner'):
        parser.add_argument(f'--{name}', required=True, type=Path)
    parser.add_argument('languages', nargs='*', default=[])
    options = parser.parse_args()
    for language in options.languages or WORDS:
        words, work = WORDS[language], options.work.resolve() / language
        work.mkdir(parents=True, exist_ok=True)
        fixtures, expected = photographs(options, language, words, work)
        environment = {**os.environ, 'CHROME_BIN': str(options.chrome),
                       'PLAYWRIGHT_CORE': str(options.playwright.parent / 'node_modules/playwright-core')}
        run('node', kit(options, language, words, work) / 'build.mjs', '--source', options.landing,
            '--logos', options.marks, '--fixtures', fixtures, '--out', work / 'out', '--only', 'scanner-hero',
            '--still', env=environment, stdout=subprocess.DEVNULL)
        for theme in ('light', 'dark'):
            target = HERE / f'scanner-hero-{language}-{theme}.webp'
            quality = compress(work / f'out/scanner-hero-{theme}.png', target, options.scanner, expected)
            print(f'{target.name}: {target.stat().st_size} bytes, quality {quality}, {len(expected)} codes read')


if __name__ == '__main__':
    main()
