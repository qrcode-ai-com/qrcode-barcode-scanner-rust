#!/usr/bin/env python3
"""Give each picture of the organization's .github repository the mark of its present file.

A page links such a picture with ?v= and the first 12 characters of its SHA-256, so that a cache fetches a
new file. test-readme-languages.py checks the pictures of this repository; those of `.github` need the
network, so this script reads them. Run it after a picture changes there, or before it is public with
--from and the folder that holds the new files. --check changes nothing.
"""
import argparse
import hashlib
from pathlib import Path
import re
import subprocess
import urllib.request

ROOT = Path(__file__).resolve().parents[1]
ASSETS = 'https://raw.githubusercontent.com/qrcode-ai-com/.github/main/profile/assets/'
# A page writes the whole address. The Streamlit app writes PROFILE + "name.gif?v=…", with PROFILE for the folder.
PICTURE = re.compile(r'(?:' + re.escape(ASSETS) + r'|\bPROFILE \+ ")([\w./-]+)\?v=([0-9a-f]{12})')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    parser.add_argument('--only', default='', help='a part of the picture name, to read a few')
    parser.add_argument('--from', dest='folder', type=Path, help='profile/assets of a checkout: a file it holds is read there')
    args = parser.parse_args()
    files = subprocess.check_output(['git', 'grep', '-lI', '.github/main/profile/assets/'], cwd=ROOT, text=True).splitlines()
    marks, old = {}, set()
    for name in files:
        text = (ROOT / name).read_text()
        for picture, mark in set(PICTURE.findall(text)):
            address = ASSETS + picture
            if args.only not in picture:
                continue
            if address not in marks:
                local = args.folder and args.folder / picture
                if local and local.is_file():
                    data = local.read_bytes()
                else:
                    with urllib.request.urlopen(address, timeout=60) as answer:
                        data = answer.read()
                marks[address] = hashlib.sha256(data).hexdigest()[:12]
            if mark != marks[address]:
                old.add(picture)
                text = text.replace(f'{picture}?v={mark}', f'{picture}?v={marks[address]}')
        if not args.check and text != (ROOT / name).read_text():
            (ROOT / name).write_text(text)
    print(f'{len(marks)} pictures read, {len(old)} with an old mark' + ''.join(f'\n  {name}' for name in sorted(old)))
    raise SystemExit(bool(args.check and old))


if __name__ == '__main__':
    main()
