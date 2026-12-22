#!/usr/bin/env python3
"""Compare the scene pictures with scenes.json, and read their codes when a scanner is given.

    python3 docs/assets/scenes/check.py            # files, sizes, hashes, recorded scores
    python3 docs/assets/scenes/check.py qrscan     # the same, then every code in three profiles

Standard library only. The scans run without a time budget, so a busy machine gives the same answer.
"""
import hashlib
import json
import re
import struct
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
LIMITS = {'image': (1500, 1000, 300_000), 'thumbnail': (480, 320, 25_000)}
TOTAL_LIMIT = 3_000_000
MIN_SCORE = 70
LINEAR = {'ean13', 'code128'}
TOLERANCE_PX = 4


def dimensions(data):
    """Width and height of a baseline or progressive JPEG, or of a WebP file."""
    if data[:4] == b'RIFF' and data[8:12] == b'WEBP':
        kind = data[12:16]
        if kind == b'VP8 ':
            width, height = struct.unpack('<HH', data[26:30])
            return width & 0x3FFF, height & 0x3FFF
        if kind == b'VP8L':
            bits = struct.unpack('<I', data[21:25])[0]
            return (bits & 0x3FFF) + 1, (bits >> 14 & 0x3FFF) + 1
        return int.from_bytes(data[24:27], 'little') + 1, int.from_bytes(data[27:30], 'little') + 1
    at = 2
    while data[:2] == b'\xff\xd8' and at + 9 < len(data):
        marker, length = data[at + 1], struct.unpack('>H', data[at + 2:at + 4])[0]
        if 0xC0 <= marker <= 0xCF and marker not in (0xC4, 0xC8, 0xCC):
            height, width = struct.unpack('>HH', data[at + 5:at + 9])
            return width, height
        at += 2 + length
    raise ValueError('neither a JPEG nor a WebP file')


def has_matrix_code(scene):
    return any(code['symbology'] not in LINEAR for code in scene['codes'])


def check_files(scene):
    problems, size = [], 0
    for role, (width, height, limit) in LIMITS.items():
        row = scene[role]
        path = HERE / row['file']
        if not path.is_file():
            problems.append(f'{row["file"]} is missing')
            continue
        data = path.read_bytes()
        size += len(data)
        if hashlib.sha256(data).hexdigest() != row['sha256'] or len(data) != row['bytes']:
            problems.append(f'{row["file"]} is not the file scenes.json describes')
        if dimensions(data) != (width, height) or (row['width'], row['height']) != (width, height):
            problems.append(f'{row["file"]} is not {width}x{height}')
        if len(data) > limit:
            problems.append(f'{row["file"]} is larger than {limit} bytes')
    if not re.fullmatch(r'#[0-9a-f]{6}', scene['dominant_color']):
        problems.append('dominant_color is not a six-digit hex colour')
    if has_matrix_code(scene) and scene['score'] < MIN_SCORE:
        problems.append(f'recorded score {scene["score"]} is under {MIN_SCORE}')
    return problems, size


def scan(scanner, path, profile):
    run = subprocess.run([scanner, '--profile', profile, '--budget-ms', '0', str(path)],
                         capture_output=True, text=True)
    return json.loads(run.stdout)


def near(expected, found):
    a, b = expected['points'], found['points']
    return expected['kind'] == found['kind'] and len(a) == len(b) and all(
        abs(p[axis] - q[axis]) <= TOLERANCE_PX for p, q in zip(a, b) for axis in 'xy')


def check_codes(scene, scanner):
    problems, path = [], HERE / scene['image']['file']
    expected = sorted((code['symbology'], code['text']) for code in scene['codes'])
    for profile in ('full', 'fast', 'frame'):
        report = scan(scanner, path, profile)
        found = {(d['symbology'], d['content']['text']): d for d in report['detections']}
        if sorted(found) != expected:
            problems.append(f'{profile}: read {sorted(found)}, expected {expected}')
            continue
        if profile != 'full':
            continue
        for code in scene['codes']:
            places = found[code['symbology'], code['text']]['occurrences']
            if not any(near(code['geometry'], place['geometry']) for place in places):
                problems.append(f'{code["text"]} is not where scenes.json puts it')
        value = (report.get('score') or {}).get('value', 0)
        if has_matrix_code(scene) and value < MIN_SCORE:
            problems.append(f'measured score {value} is under {MIN_SCORE}')
    return problems


def main(arguments):
    kit = json.loads((HERE / 'scenes.json').read_text(encoding='utf-8'))
    scanner = arguments[0] if arguments else None
    failed, total, listed = 0, 0, {'scenes.json', 'README.md', 'check.py'}
    for scene in kit['scenes']:
        problems, size = check_files(scene)
        total += size
        listed |= {scene['image']['file'], scene['thumbnail']['file']}
        if scanner and not problems:
            problems = check_codes(scene, scanner)
        failed += bool(problems)
        print(f'{"FAIL" if problems else "ok  "} {scene["name"]}: {len(scene["codes"])} code(s)')
        for problem in problems:
            print(f'     {problem}')
    extra = sorted(p.name for p in HERE.iterdir() if p.is_file() and p.name not in listed)
    if extra:
        failed += 1
        print(f'FAIL files not listed in scenes.json: {", ".join(extra)}')
    if total > TOTAL_LIMIT:
        failed += 1
        print(f'FAIL the pictures weigh {total} bytes, more than {TOTAL_LIMIT}')
    print(f'{len(kit["scenes"])} scenes, {total} bytes, '
          f'{"codes read with " + scanner if scanner else "codes not scanned"}')
    return 1 if failed else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
