#!/usr/bin/env python3
"""Prepare the folder that Tessl publishes, or check its five scenarios.

    python3 distribution/tessl/stage.py --check
    python3 distribution/tessl/stage.py DIRECTORY

The plugin is its manifest, the skill of `skills/` and the scenarios of `evals/`. A scenario is a
task that an agent does twice, with and without the skill, and a list of criteria that judges the
result. Its pictures are those of `docs/assets`: this script copies them beside each task, so the
repository keeps one copy of each.
"""

import json
import shutil
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
SKILL = Path('skills/qrcode-barcode-scanner')

# The pictures of each scenario, from docs/assets.
PICTURES = {
    'choose-between-two-prints': ['samples/poster-clear.jpg', 'samples/poster-faded.jpg'],
    'compare-a-label-with-the-order': ['samples/badge-and-box.jpg'],
    'copy-a-gs1-barcode': ['samples/carton.jpg'],
    'judge-a-poster-before-printing': ['samples/logo-too-large.jpg'],
    'read-a-market-table': ['scenes/market.jpg'],
}


def problems():
    """What stops the five scenarios from being run, one sentence each."""
    found = []
    folders = sorted(p.name for p in (HERE / 'evals').iterdir() if p.is_dir())
    if folders != sorted(PICTURES):
        found.append(f'evals/ holds {folders}, and PICTURES names {sorted(PICTURES)}')
    for name, pictures in PICTURES.items():
        folder = HERE / 'evals' / name
        missing = [f for f in ('task.md', 'criteria.json', 'scenario.json') if not (folder / f).is_file()]
        if missing:
            found.append(f'{name}: no {", ".join(missing)}')
            continue
        task = (folder / 'task.md').read_text(encoding='utf-8')
        for picture in pictures:
            if not (ROOT / 'docs/assets' / picture).is_file():
                found.append(f'{name}: docs/assets/{picture} does not exist')
            if f'pictures/{Path(picture).name}' not in task:
                found.append(f'{name}: the task does not name pictures/{Path(picture).name}')
        criteria = json.loads((folder / 'criteria.json').read_text(encoding='utf-8'))
        total = sum(row['max_score'] for row in criteria['checklist'])
        if total != 100:
            found.append(f'{name}: the criteria add up to {total}, not 100')
        scenario = json.loads((folder / 'scenario.json').read_text(encoding='utf-8'))
        if scenario.get('include') != ['./pictures']:
            found.append(f'{name}: scenario.json does not include ./pictures')
    return found


def stage(target):
    """Write the plugin in `target`, which must not exist or be empty."""
    if target.exists() and any(target.iterdir()):
        raise SystemExit(f'stage.py: {target} is not empty')
    target.mkdir(parents=True, exist_ok=True)
    shutil.copytree(HERE / '.tessl-plugin', target / '.tessl-plugin')
    shutil.copytree(ROOT / SKILL, target / SKILL)
    shutil.copytree(HERE / 'evals', target / 'evals')
    for name, pictures in PICTURES.items():
        folder = target / 'evals' / name / 'pictures'
        folder.mkdir()
        for picture in pictures:
            shutil.copyfile(ROOT / 'docs/assets' / picture, folder / Path(picture).name)


def main():
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    found = problems()
    for sentence in found:
        print(f'stage.py: {sentence}', file=sys.stderr)
    if found:
        return 1
    if sys.argv[1] != '--check':
        stage(Path(sys.argv[1]))
    print(f'{len(PICTURES)} scenarios, {sum(map(len, PICTURES.values()))} pictures')
    return 0


if __name__ == '__main__':
    sys.exit(main())
