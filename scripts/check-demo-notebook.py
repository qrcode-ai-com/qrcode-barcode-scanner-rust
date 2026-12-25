#!/usr/bin/env python3
"""Check the demo notebook: as it is committed, and after a host has run it.

  check-demo-notebook.py source NOTEBOOK --requirements FILE --page-key KEY
  check-demo-notebook.py executed NOTEBOOK [--saved COMMITTED]
  check-demo-notebook.py save NOTEBOOK COMMITTED
  check-demo-notebook.py context IGNORE [--limit MEGABYTES]
  check-demo-notebook.py --self-test

`source` judges the notebook as committed:

  saved     every code cell stores what one run from top to bottom printed, and no cell an error:
            a visitor who cannot run it yet, as on Colab without an account, sees the results
  links     its first cell shows six QR Code AI links, each with its exact address: the two
            scanner pages, the two guides of the notebook (its page KEY on the site, such as
            sdk/python) and the two generator pages; its text cells also show the link QR code
            generator, the Code 128 generator and the two scanner apps
  version   the version its install cell pins is the one FILE pins (binder/requirements.txt, which
            a notebook host installs before the notebook opens)
  hashes    FILE pins that one requirement with --hash values, so pip refuses any other file

`executed` judges a copy a host ran from top to bottom (Run All, `jupyter execute` or
`jupyter nbconvert --execute`): every code cell ran, in order, and none ended in an error. The
cells assert their own results, so a cell without an error did what it says. With `--saved`, the
outputs the committed notebook stores must be the ones of this run: the same text and the same
pictures, cell by cell. Only the lines that name the machine may differ (MACHINE below), and what
pip prints in the install cell, which depends on the host.

`save` copies the outputs of such a run into the committed notebook, once both hold the same code.

`context` judges what Binder copies into a session. IGNORE (binder/.dockerignore) must leave
everything out, then name what a session needs, each a tracked file or folder, the folder of IGNORE
and examples/notebooks among them. What git tracks there may weigh MEGABYTES at most. Without this,
Binder sends its builder the whole repository and its history, more than 1 GB, and gives up.

Stdlib only. Exit 0 when the notebook passes, 1 when it does not, 2 for usage or a missing input.
"""
import argparse
import fnmatch
import json
import pathlib
import re
import subprocess
import sys

PACKAGE = "qrcode-barcode-scanner"
SITE = "https://qrcode-ai.com/en-US"


def links_of(page_key):
    """The six links of a notebook whose guide is PAGE_KEY on the site, in three pairs."""
    return (
        f"{SITE}/qr-code-scanner",
        f"{SITE}/barcode-scanner",
        f"{SITE}/qr-code-scanner/{page_key}",
        f"{SITE}/barcode-scanner/{page_key}",
        f"{SITE}/qr-code-generator",
        f"{SITE}/barcode-generator",
    )


def more_links():
    """The four links the text cells show besides those six."""
    return (
        f"{SITE}/qr-code-generator/link",
        f"{SITE}/barcode-generator/code-128",
        f"{SITE}/qr-code-scanner/app",
        f"{SITE}/barcode-scanner/app",
    )


# The start of each printed line that names the machine: its Python, and the wheel pip chose for it.
MACHINE = re.compile(r"^(Python |Native module SHA-256: |It is the module of the PyPI wheel ).*$", re.M)
PIN = re.compile(rf"(?<![\w.-]){re.escape(PACKAGE)}==([0-9]+\.[0-9]+\.[0-9]+)(?![\w.])")
MARKDOWN_LINK = re.compile(r"\]\(([^)\s]+)\)")


def text(cell):
    source = cell.get("source", "")
    return "".join(source) if isinstance(source, list) else str(source)


def code_cells(notebook):
    return [cell for cell in notebook.get("cells", []) if cell.get("cell_type") == "code"]


def joined(outputs):
    """The outputs of a cell with each stream whole: a host may cut one stream into several outputs,
    even in the middle of a line."""
    whole = []
    for output in outputs:
        if output.get("output_type") == "stream":
            printed = text({"source": output.get("text", "")})
            if whole and whole[-1].get("output_type") == "stream" and whole[-1].get("name") == output.get("name"):
                printed = "".join(whole.pop()["text"]) + printed
            output = {**output, "text": printed.splitlines(keepends=True)}
        whole.append(output)
    return whole


def outputs_of(cell):
    """What a code cell printed and showed, as comparable rows: (stream name, text) or
    (type, {mime: data}). The machine's lines are masked once each stream is whole."""
    rows = []
    for output in joined(cell.get("outputs", [])):
        if output.get("output_type") == "stream":
            rows.append((str(output.get("name")), MACHINE.sub(r"\1", "".join(output["text"]))))
        else:
            rows.append((str(output.get("output_type")),
                         {mime: text({"source": data}).strip() for mime, data in sorted(output.get("data", {}).items())}))
    return rows


def judge_saved(notebook):
    """The problems of the outputs a committed notebook stores; none when one run wrote them all."""
    cells = code_cells(notebook)
    problems = [problem.replace("executed:", "saved:", 1) for problem in judge_executed(notebook)]
    problems += [f"saved: code cell {index} stores no output" for index, cell in enumerate(cells, 1)
                 if not cell.get("outputs")]
    return problems


def judge_same(executed, committed):
    """The problems of a run against the notebook it ran; none when it printed what is stored."""
    ran, stored = code_cells(executed), code_cells(committed)
    if [text(cell) for cell in ran] != [text(cell) for cell in stored]:
        return ["same: the run and the committed notebook do not hold the same code cells"]
    return [f"same: code cell {index} stores another output than this run gave"
            for index, (one, other) in enumerate(zip(ran, stored), 1)
            if "pip install" not in text(one) and outputs_of(one) != outputs_of(other)]


def save(executed, committed):
    """The committed notebook with the outputs of a run of the same code."""
    result = json.loads(json.dumps(committed))
    for one, other in zip(code_cells(executed), code_cells(result)):
        other["execution_count"] = one["execution_count"]
        other["outputs"] = joined(one["outputs"])
    return result


def judge_source(notebook, requirements, page_key):
    """The problems of the committed notebook, as text; none when it passes."""
    problems = judge_saved(notebook)
    cells = notebook.get("cells", [])
    first = text(cells[0]) if cells and cells[0].get("cell_type") == "markdown" else ""
    shown = MARKDOWN_LINK.findall(first)
    for address in links_of(page_key):
        if address not in shown:
            problems.append(f"links: the first cell has no link to {address}")
    anywhere = {address for cell in cells if cell.get("cell_type") == "markdown"
                for address in MARKDOWN_LINK.findall(text(cell))}
    problems += [f"links: no text cell has a link to {address}" for address in more_links() if address not in anywhere]
    pinned = sorted({version for cell in code_cells(notebook) for version in PIN.findall(text(cell))
                     if "pip install" in text(cell)})
    lines = [line.strip() for line in requirements.splitlines()
             if line.strip() and not line.strip().startswith("#")]
    required = PIN.findall(" ".join(lines))
    if len(pinned) != 1:
        problems.append(f"version: the notebook's install cells pin {pinned or 'no version'}, expected exactly one")
    if len(required) != 1 or len([line for line in lines if not line.startswith("--hash=")]) != 1:
        problems.append("version: the requirements file does not hold exactly one pinned requirement")
    elif pinned and pinned != required:
        problems.append(f"version: the notebook installs {pinned[0]}, the requirements file {required[0]}")
    if not re.search(r"--hash=sha256:[0-9a-f]{64}", requirements):
        problems.append("hashes: the requirements file pins no --hash=sha256 value")
    return problems


def judge_executed(notebook):
    """The problems of a notebook a host ran from top to bottom; none when it passes."""
    problems = []
    cells = code_cells(notebook)
    if not cells:
        problems.append("executed: the notebook has no code cell")
    counts = [cell.get("execution_count") for cell in cells]
    for index, (cell, count) in enumerate(zip(cells, counts), 1):
        if not isinstance(count, int):
            problems.append(f"executed: code cell {index} did not run")
        for output in cell.get("outputs", []):
            if output.get("output_type") == "error":
                problems.append(f"executed: code cell {index} ended in {output.get('ename')}: "
                                f"{str(output.get('evalue'))[:200]}")
    ran = [count for count in counts if isinstance(count, int)]
    if ran != sorted(ran) or len(set(ran)) != len(ran):
        problems.append(f"executed: the cells did not run once each, in order (counts {counts})")
    return problems


def judge_context(ignore, tracked, folder, limit):
    """IGNORE is the text of the file, TRACKED the size of each tracked file, FOLDER where IGNORE is."""
    lines = [line.strip() for line in ignore.splitlines() if line.strip() and not line.strip().startswith("#")]
    if lines[:1] != ["*"]:
        return ["context: the first rule must be *, which leaves everything out"]
    problems = [f"context: {line} leaves out more after the first rule" for line in lines[1:] if not line.startswith("!")]
    kept = [line[1:].strip("/") for line in lines[1:] if line.startswith("!")]
    held = {}
    for rule in kept:
        found = {path: size for path, size in tracked.items()
                 if path.startswith(rule + "/") or fnmatch.fnmatchcase(path, rule)}
        if not found:
            problems.append(f"context: {rule} names nothing that git tracks")
        held.update(found)
    for needed in (folder, "examples/notebooks"):
        if needed not in kept:
            problems.append(f"context: the session does not hold {needed}")
    weight = sum(held.values()) / 1e6
    if weight > limit:
        problems.append(f"context: {weight:.1f} MB, more than {limit:g}")
    return problems


def tracked_files():
    names = subprocess.run(["git", "ls-files", "-z"], check=True, capture_output=True).stdout.decode().split("\0")
    return {name: pathlib.Path(name).lstat().st_size for name in names if name and pathlib.Path(name).exists()}


def self_test():
    requirements = f"# pinned\n{PACKAGE}==9.9.9 \\\n    --hash=sha256:{'ab' * 32} \\\n    --hash=sha256:{'cd' * 32}\n"
    links = links_of("sdk/test")
    intro = "# Title\n\n" + " · ".join(f"[page {index}]({address})" for index, address in enumerate(links))
    more = "Also " + " and ".join(f"[page]({address})" for address in more_links())
    good = {"cells": [
        {"cell_type": "markdown", "source": intro},
        {"cell_type": "code", "source": [f"%pip install --quiet {PACKAGE}==9.9.9\n"], "execution_count": 1,
         "outputs": [{"output_type": "stream", "name": "stdout", "text": ["Note: restart\n"]}]},
        {"cell_type": "markdown", "source": more},
        {"cell_type": "code", "source": "print(1)", "execution_count": 2, "outputs": [
            {"output_type": "display_data", "data": {"image/png": "aGk=\n"}, "metadata": {}},
            {"output_type": "stream", "name": "stdout", "text": "Python 3.12.1 on Linux x86_64\nqr_code 1\n"}]},
    ]}
    failures = []

    def expect(name, problems, needle):
        if (needle is None) != (not problems) or (needle and not any(needle in row for row in problems)):
            failures.append(f"{name}: {problems}")

    def source(name, change, needle, requirements=requirements):
        notebook = json.loads(json.dumps(good))
        change(notebook)
        expect(name, judge_source(notebook, requirements, "sdk/test"), needle)

    source("good", lambda nb: None, None)
    source("no-output", lambda nb: nb["cells"][3].update(outputs=[]), "saved: code cell 2 stores no output")
    source("no-count", lambda nb: nb["cells"][1].update(execution_count=None), "saved: code cell 1 did not run")
    source("two-runs", lambda nb: nb["cells"][1].update(execution_count=3), "saved: the cells did not run once each, in order")
    source("stored-error", lambda nb: nb["cells"][3].update(
        outputs=[{"output_type": "error", "ename": "ValueError", "evalue": "QRS-001"}]), "saved: code cell 2 ended in ValueError")
    for address in more_links():
        source(f"missing {address}", lambda nb: nb["cells"][2].update(source=more.replace(f"({address})", "(https://example.test/)")),
               f"no text cell has a link to {address}")
    source("missing-scanner-page", lambda nb: nb["cells"][0].update(source=intro.replace(f"({links[1]})", "(https://example.test/)")),
           "no link to https://qrcode-ai.com/en-US/barcode-scanner")
    source("missing-guide", lambda nb: nb["cells"][0].update(source=intro.replace(f"({links[2]})", "(https://example.test/)")),
           "no link to https://qrcode-ai.com/en-US/qr-code-scanner/sdk/test")
    source("missing-generator", lambda nb: nb["cells"][0].update(source=intro.replace(f"({links[4]})", "(https://example.test/)")),
           "no link to https://qrcode-ai.com/en-US/qr-code-generator")
    source("link-not-first", lambda nb: nb["cells"].insert(0, {"cell_type": "markdown", "source": "# Other"}),
           "no link to https://qrcode-ai.com/en-US/qr-code-scanner")
    source("other-version", lambda nb: nb["cells"][1].update(source=f"%pip install {PACKAGE}==9.9.8"),
           "the notebook installs 9.9.8, the requirements file 9.9.9")
    source("no-pin", lambda nb: nb["cells"][1].update(source=f"%pip install {PACKAGE}"), "pin no version")
    source("no-hash", lambda nb: None, "pins no --hash", requirements=f"{PACKAGE}==9.9.9\n")
    source("two-requirements", lambda nb: None, "exactly one pinned requirement",
           requirements=requirements + "other==1.0.0\n")

    def executed(name, change, needle):
        notebook = json.loads(json.dumps(good))
        change(notebook)
        expect(name, judge_executed(notebook), needle)

    executed("ran", lambda nb: None, None)
    executed("not-run", lambda nb: nb["cells"][3].update(execution_count=None), "code cell 2 did not run")
    executed("error", lambda nb: nb["cells"][3].update(
        outputs=[{"output_type": "error", "ename": "AssertionError", "evalue": "fast"}]), "ended in AssertionError: fast")
    executed("out-of-order", lambda nb: nb["cells"][1].update(execution_count=5), "did not run once each, in order")
    executed("no-code", lambda nb: nb.update(cells=[nb["cells"][0]]), "has no code cell")

    def same(name, change, needle):
        notebook = json.loads(json.dumps(good))
        change(notebook)
        expect(name, judge_same(notebook, good), needle)

    shown = good["cells"][3]["outputs"]
    same("same", lambda nb: None, None)
    same("other-machine", lambda nb: nb["cells"][3].update(outputs=[
        shown[0], {**shown[1], "text": "Python 3.14.0 on Darwin arm64\nqr_code 1\n"}]), None)
    same("cut-stream", lambda nb: nb["cells"][3].update(outputs=[
        shown[0], {**shown[1], "text": "Python 3.12.1 on Linux x86_64\n"}, {**shown[1], "text": ["qr_code 1\n"]}]), None)
    same("cut-line", lambda nb: nb["cells"][3].update(outputs=[
        shown[0], {**shown[1], "text": "Python"}, {**shown[1], "text": [" 3.14.0 on Darwin arm64\n", "qr_code 1\n"]}]), None)
    same("cut-line-other-text", lambda nb: nb["cells"][3].update(outputs=[
        shown[0], {**shown[1], "text": "Python"}, {**shown[1], "text": " 3.14.0 on Darwin arm64\nqr_code 2\n"}]),
         "same: code cell 2")
    same("other-stream", lambda nb: nb["cells"][3].update(outputs=[
        shown[0], {**shown[1], "text": "Python 3.12.1 on Linux x86_64\n"},
        {"output_type": "stream", "name": "stderr", "text": "qr_code 1\n"}]), "same: code cell 2")
    same("other-text", lambda nb: nb["cells"][3].update(outputs=[
        shown[0], {**shown[1], "text": "Python 3.12.1 on Linux x86_64\nqr_code 2\n"}]), "same: code cell 2")
    same("other-picture", lambda nb: nb["cells"][3].update(outputs=[
        {**shown[0], "data": {"image/png": "aG8="}}, shown[1]]), "same: code cell 2")
    same("missing-line", lambda nb: nb["cells"][3].update(outputs=[shown[0], {**shown[1], "text": "qr_code 1\n"}]), "same: code cell 2")
    same("pip-notice", lambda nb: nb["cells"][1].update(outputs=[
        {"output_type": "stream", "name": "stderr", "text": "[notice] A new release of pip is available\n"}]), None)
    same("other-code", lambda nb: nb["cells"][3].update(source="print(2)"), "do not hold the same code cells")
    bare = json.loads(json.dumps(good))
    for cell in code_cells(bare):
        cell.update(outputs=[], execution_count=None)
    cut = json.loads(json.dumps(good))
    cut["cells"][3]["outputs"] = [
        shown[0], {**shown[1], "text": "Python"}, {**shown[1], "text": [" 3.12.1 on Linux x86_64\n", "qr_code 1\n"]}]
    stored = save(cut, bare)
    if judge_same(good, stored) or stored["cells"][3]["outputs"][1:] != [
            {**shown[1], "text": ["Python 3.12.1 on Linux x86_64\n", "qr_code 1\n"]}]:
        failures.append("save: the notebook does not store the outputs of the run, each stream whole")
    files = {"binder/requirements.txt": 1000, "examples/notebooks/a.ipynb": 2000000, "LICENSE": 1000, "site/a.jpg": 90000000}
    rules = "# note\n*\n!binder\n!examples/notebooks\n!LICENSE*\n"
    for name, ignore, needle in (
            ("good", rules, None),
            ("everything", "", "the first rule must be *"),
            ("exclusions-only", "site\n", "the first rule must be *"),
            ("too-heavy", rules + "!site\n", "MB, more than 20"),
            ("unknown", rules + "!sites\n", "sites names nothing"),
            ("no-notebook", rules.replace("!examples/notebooks\n", ""), "does not hold examples/notebooks"),
            ("no-requirements", rules.replace("!binder\n", ""), "does not hold binder"),
            ("out-again", rules + "binder\n", "binder leaves out more")):
        expect(f"context/{name}", judge_context(ignore, files, "binder", 20), needle)
    for failure in failures:
        print(f"SELF-TEST FAILED · {failure}", file=sys.stderr)
    print(f"self-test: {'FAILED' if failures else 'ok'} (17 committed notebooks, 5 executed notebooks, 11 comparisons, 1 save, 8 contexts)")
    return 1 if failures else 0


def main(argv=None):
    parser = argparse.ArgumentParser(description="Check the demo notebook.")
    parser.add_argument("--self-test", action="store_true")
    commands = parser.add_subparsers(dest="command")
    one = commands.add_parser("source", help="judge the notebook as committed")
    one.add_argument("notebook")
    one.add_argument("--requirements", required=True, help="the requirements file a notebook host installs")
    one.add_argument("--page-key", required=True, help="the notebook's guide on the site, such as sdk/python")
    two = commands.add_parser("executed", help="judge a copy a host ran from top to bottom")
    two.add_argument("notebook")
    two.add_argument("--saved", help="the committed notebook, whose stored outputs must be the ones of this run")
    three = commands.add_parser("save", help="store the outputs of a run in the committed notebook")
    three.add_argument("notebook", help="the notebook a host ran")
    three.add_argument("committed", help="the committed notebook, rewritten in place")
    four = commands.add_parser("context", help="judge what Binder copies into a session, from the repository's root")
    four.add_argument("ignore", help="the .dockerignore beside the requirements")
    four.add_argument("--limit", type=float, default=20, help="the most megabytes a session may take")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    if not args.command:
        parser.print_usage(sys.stderr)
        return 2
    if args.command == "context":
        path = pathlib.Path(args.ignore)
        try:
            problems = judge_context(path.read_text(encoding="utf-8"), tracked_files(), path.parent.as_posix(), args.limit)
        except (OSError, subprocess.CalledProcessError) as error:
            print(f"check-demo-notebook: {error}", file=sys.stderr)
            return 2
        for problem in problems:
            print(f"FAILED · {problem}", file=sys.stderr)
        print(f"{'FAILED' if problems else 'ok'}    {args.ignore} · context")
        return 1 if problems else 0
    try:
        notebook = json.loads(pathlib.Path(args.notebook).read_text(encoding="utf-8"))
        requirements = pathlib.Path(args.requirements).read_text(encoding="utf-8") if args.command == "source" else ""
        beside = args.committed if args.command == "save" else getattr(args, "saved", None)
        committed = json.loads(pathlib.Path(beside).read_text(encoding="utf-8")) if beside else None
    except (OSError, ValueError) as error:
        print(f"check-demo-notebook: {error}", file=sys.stderr)
        return 2
    if not isinstance(notebook, dict) or (beside and not isinstance(committed, dict)):
        print("check-demo-notebook: the file does not hold one notebook", file=sys.stderr)
        return 2
    if args.command == "source":
        problems = judge_source(notebook, requirements, args.page_key)
    elif args.command == "save":
        problems = judge_executed(notebook)
        if [text(cell) for cell in code_cells(notebook)] != [text(cell) for cell in code_cells(committed)]:
            problems.append("save: the run and the committed notebook do not hold the same code cells")
        if not problems:
            pathlib.Path(beside).write_text(
                json.dumps(save(notebook, committed), indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    else:
        problems = judge_executed(notebook) + (judge_same(notebook, committed) if committed else [])
    for problem in problems:
        print(f"FAILED · {problem}", file=sys.stderr)
    print(f"{'FAILED' if problems else 'ok'}    {args.notebook} · {args.command}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
