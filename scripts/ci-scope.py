#!/usr/bin/env python3
"""Decide whether a pull request touches the engine, for ci.yml.

ci.yml builds and tests the Rust workspace, the native Node package and the
WASM package on three systems. A pull request that only changes an
integration, an example, the documentation, a prepared submission, the MCP
bundle (built by mcpb.yml from the published server), the publisher site
(staged by publisher-site.yml), the README counts, README list, README films and release
pins that come with a new integration, or a workflow other than ci.yml and the
reusable workflows it calls, does not change any of that: those trees consume
the published artifacts and have their own workflows. For such a pull request
the heavy jobs are skipped; lint (publish guards, every workflow file) and
packaging (README, licence, recipe and pin checks) still run.

The test job has a second question: a macOS machine is the scarce one, and a
request that changes no Rust source, fixture or specification gives the macOS
row the same program to test as the last push to main. Its answer is `macos`:
false leaves that row out, while the Linux and Windows rows still run. A push
to main always runs the three.

Usage:
    ci-scope.py --files FILE      read changed paths, one per line, from FILE
    ci-scope.py --git BASE HEAD   list the paths with git diff --name-only
    ci-scope.py --self-test

It prints `engine=true` or `engine=false`, then `macos=true` or `macos=false`,
and appends the same lines to $GITHUB_OUTPUT when that variable is set.
Anything unexpected answers true: an empty list, an unreadable diff, a path
outside the allowlist. Exit 0 on a decision, 1 on a failed self-test, 2 on
usage.
"""

import argparse
import fnmatch
import os
import subprocess
import sys
from pathlib import Path

# Paths whose changes never reach what the gated ci.yml jobs build or read. Keep
# this list short and literal: a new entry must be a path that no gated job
# reads. The README, licence and release-pin checks below run in the packaging
# job, which is never gated; every workflow file is judged by lint, never gated.
OUTSIDE_ENGINE = (
    'integrations/*',
    'examples/*',
    'docs/*',
    'distribution/submissions/*',
    'distribution/mcpb/*',
    'distribution/publisher/*',
    'scripts/build-mcpb-bundle.py',
    'scripts/build-publisher-pictures.py',
    'scripts/check-public-samples.py',
    'scripts/check-site-links.py',
    'distribution/readme-films.json',
    'distribution/releases/pins.toml',
    'scripts/add-film.py',
    'scripts/build-readme-actions.py',
    'scripts/build-readme-licensing.py',
    'scripts/joomla_demo.py',
    'scripts/maintained-readmes.txt',
    'scripts/readme_films.py',
    'scripts/readme_prose.py',
    'scripts/site-pages.json',
    'scripts/stage-publisher-site.py',
    'scripts/test-licensing.py',
    'scripts/test-public-samples.py',
    'scripts/test-readme-actions.py',
    'scripts/test-readme-languages.py',
    'scripts/test-site-links.py',
    '.github/workflows/*',
)

# What the macOS row of the test job adds nothing to, besides the paths above: no Rust source, no
# fixture, no golden of spec/ and no program of xtask is here. The workspace tests read three files
# of scripts/ (bench-node.mjs, bench-wasm.mjs, build-wasm.sh) and two Python programs are the job's
# own (KEEPS_MACOS); no other .py is read. README.md is compared as text by one test, which the
# Linux and Windows rows run.
OUTSIDE_MACOS = (
    'bindings/dotnet/*',
    'bindings/go/*',
    'bindings/php/*',
    'bindings/ruby/*',
    'bindings/swift/*',
    'binder/*',
    'distribution/*',
    'scripts/*.py',
    'skills/*',
    'tests/consumers/*',
)
KEEPS_MACOS = ('scripts/check-type-parity.py', 'scripts/ci-scope.py')

# Workflow files the gated jobs run: ci.yml itself and the reusable workflows it
# calls. A change to one of them always runs everything.
ENGINE_WORKFLOWS = (
    '.github/workflows/ci.yml',
    '.github/workflows/wasm-browser.yml',
)


def outside_engine(path):
    if path in ENGINE_WORKFLOWS:
        return False
    if path.startswith('.github/workflows/') and path.count('/') != 2:
        return False
    return any(fnmatch.fnmatchcase(path, pat) for pat in OUTSIDE_ENGINE)


def touches_engine(paths):
    """True unless every path is outside the engine. An empty list is true."""
    cleaned = [p.strip() for p in paths if p.strip()]
    if not cleaned:
        return True
    return not all(outside_engine(p) for p in cleaned)


def outside_macos(path):
    if path in KEEPS_MACOS:
        return False
    if '/' not in path:
        return path.endswith('.md')
    return outside_engine(path) or any(fnmatch.fnmatchcase(path, pat) for pat in OUTSIDE_MACOS)


def touches_macos(paths):
    """True unless every path is one the macOS tests have nothing new to say about."""
    cleaned = [p.strip() for p in paths if p.strip()]
    if not cleaned:
        return True
    return not all(outside_macos(p) for p in cleaned)


def git_paths(base, head):
    out = subprocess.run(['git', 'diff', '--name-only', '--no-renames', base, head],
                                              capture_output=True, text=True, check=False)
    if out.returncode != 0:
        print(f'git diff failed ({out.returncode}): {out.stderr.strip()}', file=sys.stderr)
        return None
    return out.stdout.splitlines()


def emit(engine, macos):
    lines = ''.join(f'{name}={"true" if value else "false"}\n'
                    for name, value in (('engine', engine), ('macos', macos)))
    print(lines, end='')
    target = os.environ.get('GITHUB_OUTPUT')
    if target:
        with open(target, 'a', encoding='utf-8') as handle:
            handle.write(lines)


def self_test():
    cases = (
        ('empty list', [], True),
        ('blank lines only', ['', '  '], True),
        ('one integration', ['integrations/canva/src/app.tsx'], False),
        ('integration and its workflow', ['integrations/zapier/index.js',
                                                                            '.github/workflows/integration-zapier.yml'], False),
        ('example and docs', ['examples/codepen/index.html', 'docs/assets/banner.svg'], False),
        ('prepared submission', ['distribution/submissions/gemini.md'], False),
        ('the mcp bundle and its builder', ['distribution/mcpb/check/consumer.mjs',
                                            'distribution/mcpb/manifest.json',
                                            'scripts/build-mcpb-bundle.py'], False),
        ('core source', ['crates/qrcode-ai-scanner/src/lib.rs'], True),
        ('gs1 crate source', ['crates/qrcode-ai-gs1/src/lib.rs'], True),
        ('gs1 vendored dictionary', ['crates/qrcode-ai-gs1/third_party/gs1-syntax-dictionary/NOTICE'], True),
        ('integration plus core', ['integrations/canva/a.ts', 'crates/x/src/lib.rs'], True),
        ('ci.yml itself', ['.github/workflows/ci.yml'], True),
        ('another workflow', ['.github/workflows/python.yml'], False),
        ('the reusable browser workflow', ['.github/workflows/wasm-browser.yml'], True),
        ('a nested workflow path', ['.github/workflows/sub/x.yml'], True),
        ('readme counts and pins', ['integrations/x/README.md', 'scripts/test-licensing.py',
                                    'scripts/test-readme-actions.py', 'scripts/readme_prose.py',
                                    'distribution/releases/pins.toml',
                                    'scripts/maintained-readmes.txt'], False),
        ('a new film on the READMEs and the site', ['distribution/readme-films.json', 'scripts/add-film.py',
                                                     'scripts/readme_films.py', 'docs/assets/films/n8n.jpg',
                                                     'distribution/publisher/films/n8n.json'], False),
        ('another script', ['integrations/x/a.js', 'scripts/package-inspect.py'], True),
        ('another distribution file', ['distribution/releases/other.toml'], True),
        ('the pins self-test script', ['scripts/release-fanout.py'], True),
        ('npm readme copied by node-smoke', ['distribution/npm/README.md'], True),
        ('root readme', ['README.md'], True),
        ('lockfile', ['Cargo.lock'], True),
        ('lookalike prefix', ['integrations-old/x'], True),
    )
    macos = (
        ('macos: empty list', [], True),
        ('macos: core source', ['crates/qrcode-ai-scanner/src/lib.rs', 'CHANGELOG.md'], True),
        ('macos: a crate readme, whose examples are doctests', ['crates/qrcode-ai-scanner/README.md'], True),
        ('macos: a fixture', ['fixtures/symbology/ean13.png'], True),
        ('macos: a golden', ['spec/examples/clean-url.json'], True),
        ('macos: xtask', ['xtask/src/bench/proc.rs'], True),
        ('macos: the bench worker', ['bench/worker/main.rs.in'], True),
        ('macos: a corpus list', ['corpus.toml'], True),
        ('macos: lockfile', ['Cargo.lock'], True),
        ('macos: nextest settings', ['.config/nextest.toml'], True),
        ('macos: a script the tests start', ['scripts/bench-wasm.mjs'], True),
        ('macos: a script the tests hash', ['scripts/build-wasm.sh'], True),
        ('macos: the parity program', ['scripts/check-type-parity.py'], True),
        ('macos: this program', ['scripts/ci-scope.py'], True),
        ('macos: a mirror the parity program reads', ['bindings/flutter/lib/report.dart'], True),
        ('macos: ci.yml', ['.github/workflows/ci.yml'], True),
        ('macos: an unknown folder', ['new-folder/x'], True),
        ('macos: an unknown file at the root', ['rust-toolchain.toml'], True),
        ('macos: release notes and front page', ['CHANGELOG.md', 'README.md', 'RELEASING.md'], False),
        ('macos: a release script and its recipes', ['scripts/release-fanout.py', 'distribution/releases/v1.json',
                                                     'distribution/debian/build.sh'], False),
        ('macos: a binding with its own workflow', ['bindings/dotnet/src/Scanner.cs', 'bindings/go/qrscan.go'], False),
        ('macos: one integration', ['integrations/x/a.js', 'docs/a.md', 'skills/x/SKILL.md'], False),
        ('macos: a release script plus the core', ['scripts/release-fanout.py', 'crates/x/src/lib.rs'], True),
    )
    failed = 0
    for rule, table in ((touches_engine, cases), (touches_macos, macos)):
        for label, paths, want in table:
            got = rule(paths)
            if got is not want:
                failed += 1
                print(f'FAIL {label}: got {got}, want {want}')
    # The two answers never disagree the wrong way: no macOS row without the job that holds it.
    for label, paths, _ in cases + macos:
        if touches_macos(paths) and not touches_engine(paths):
            failed += 1
            print(f'FAIL {label}: macos is true and engine is false')
    total = 2 * len(cases) + 2 * len(macos)
    print(f'self-test: {total - failed}/{total} passed')
    return 1 if failed else 0


def main():
    parser = argparse.ArgumentParser(description=__doc__,
                                                                      formatter_class=argparse.RawDescriptionHelpFormatter)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument('--files', type=Path)
    group.add_argument('--git', nargs=2, metavar=('BASE', 'HEAD'))
    group.add_argument('--self-test', action='store_true')
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if args.files:
        paths = args.files.read_text(encoding='utf-8').splitlines()
    else:
        paths = git_paths(*args.git)
    if paths is None:
        emit(True, True)
    else:
        emit(touches_engine(paths), touches_macos(paths))
    return 0


if __name__ == '__main__':
    sys.exit(main())
