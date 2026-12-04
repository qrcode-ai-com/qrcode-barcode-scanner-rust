#!/usr/bin/env python3
"""Check that a new Flutter app resolves one exact hosted version of a package from pub.dev.

  pubdev-resolution.py --app DIR --package NAME --version X.Y.Z --record FILE

The destination-acceptance jobs of the Flutter package run it after `flutter pub add NAME:X.Y.Z`
in the app they created, on Android and on iOS alike. It fails unless:

- pubspec.yaml declares the package once, as `NAME: X.Y.Z`: no path, git or override;
- pubspec.lock holds it as a direct main dependency, source hosted, url https://pub.dev, with the
  archive_sha256 pub.dev's API gives for that version;
- .dart_tool/package_config.json roots it at that archive unpacked in the pub cache.

It writes what it read to FILE, prints one line naming the version, source, url and sha256, adds
that line to $GITHUB_STEP_SUMMARY and the package root as PACKAGE_ROOT to $GITHUB_ENV when they
are set.
"""

import argparse
import json
import os
import pathlib
import re
import sys
import urllib.request


def lock_entry(lock, package):
    """The package's entry of pubspec.lock, read line by line: pub writes it in one fixed layout."""
    entry, inside, section = {}, False, None
    for line in lock.splitlines():
        if line == f'  {package}:':
            inside = True
        elif inside and line.startswith('    '):
            key, _, value = line.strip().partition(':')
            value = value.strip().strip('"')
            if line.startswith('      '):
                entry[section][key] = value
            elif value:
                entry[key] = value
            else:
                section, entry[key] = key, {}
        elif inside:
            break
    return entry


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--app', type=pathlib.Path, required=True, help='the app that added the package')
    parser.add_argument('--package', required=True)
    parser.add_argument('--version', required=True, help='the exact version, X.Y.Z')
    parser.add_argument('--record', type=pathlib.Path, required=True, help='where to write what was read')
    args = parser.parse_args()
    app, package, version = args.app, args.package, args.version
    problems = []

    # One hosted dependency at one exact version: no path, no git, no override.
    spec = (app / 'pubspec.yaml').read_text(encoding='utf-8')
    declared = [line for line in spec.splitlines() if re.match(rf'\s*{package}\s*:', line)]
    if declared != [f'  {package}: {version}']:
        problems.append(f'pubspec.yaml declares {declared}, not ["  {package}: {version}"]')
    if re.search(r'^dependency_overrides\s*:', spec, re.M) or (app / 'pubspec_overrides.yaml').exists():
        problems.append('the app overrides a dependency')

    entry = lock_entry((app / 'pubspec.lock').read_text(encoding='utf-8'), package)
    # The archive pub.dev serves for that version.
    with urllib.request.urlopen(f'https://pub.dev/api/packages/{package}/versions/{version}', timeout=60) as answer:
        published = json.load(answer)
    want = {'dependency': 'direct main', 'source': 'hosted', 'version': version,
            'description': {'name': package, 'sha256': published['archive_sha256'], 'url': 'https://pub.dev'}}
    if entry != want:
        problems.append(f'pubspec.lock holds {entry}, not {want}')

    # The package the build reads is that archive, unpacked in the pub cache.
    config = json.loads((app / '.dart_tool/package_config.json').read_text(encoding='utf-8'))
    roots = [row['rootUri'] for row in config['packages'] if row['name'] == package]
    root = roots[0].removeprefix('file://').rstrip('/') if len(roots) == 1 else ''
    if not root.endswith(f'/hosted/pub.dev/{package}-{version}'):
        problems.append(f'.dart_tool/package_config.json roots {package} at {roots}')

    record = {'pubspec': declared, 'pubspec_lock': entry, 'package_root': root,
              'pub_dev': {key: published[key] for key in ('version', 'archive_sha256', 'archive_url', 'published')}}
    args.record.write_text(json.dumps(record, indent=2) + '\n', encoding='utf-8')
    print(json.dumps(record, indent=2))
    for problem in problems:
        print(f'FAIL  {problem}')
    if problems:
        return 1

    line = (f"pubspec.lock: {package} {entry['version']}, source {entry['source']}, url {entry['description']['url']}, "
            f"sha256 {entry['description']['sha256']}, equal to pub.dev's archive_sha256")
    print(line)
    if os.environ.get('GITHUB_STEP_SUMMARY'):
        with open(os.environ['GITHUB_STEP_SUMMARY'], 'a', encoding='utf-8') as summary:
            summary.write(f'{line}\n\n')
    if os.environ.get('GITHUB_ENV'):
        with open(os.environ['GITHUB_ENV'], 'a', encoding='utf-8') as env:
            env.write(f'PACKAGE_ROOT={root}\n')
    return 0


if __name__ == '__main__':
    sys.exit(main())
