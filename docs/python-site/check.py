#!/usr/bin/env python3
"""Run every example of the Python documentation site and compare its exact output.

Each page is one session: its blocks run in order, in a new folder, and share their variables.
  sh      `python -m pip install` of the pinned package, or `curl` of a sample of this repository;
          the sample is copied from fixtures/, or really downloaded with --network
  python  executed; the text block that follows is its exact output
  text    the output of the python block before it
Any other block is refused, so no example can stay outside this check.

    check.py                run the pages with the installed package
    check.py --network      also download each sample and request every link
    check.py --self-test    a wrong output, an unknown block and a missing link are refused
"""
import argparse
import contextlib
import hashlib
import io
import os
import pathlib
import re
import shlex
import tempfile
import urllib.request

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
SITE = "https://qrcode-ai.com/en-US/"
TARGETS = [SITE + path for path in (
    "qr-code-scanner", "barcode-scanner", "qr-code-generator", "barcode-generator",
    "qr-code-generator/link", "barcode-generator/code-128", "qr-code-scanner/app",
    "barcode-scanner/app", "qr-code-scanner/sdk/python", "barcode-scanner/sdk/python")]
SAMPLE = re.compile(r"https://raw\.githubusercontent\.com/qrcode-ai-com/qrcode-barcode-scanner-rust/"
                    r"v(\d+\.\d+\.\d+)/(fixtures/[\w./-]+)$")
FENCE = re.compile(r"^(`{3,})([^\n`]*)\n(.*?)^\1[ \t]*$", re.M | re.S)


class Refused(Exception):
    """An example or a link that does not hold."""


def pages():
    return sorted(path for path in HERE.glob("*.md") if path.name != "LISTING.md")


def fetch(url):
    request = urllib.request.Request(url, headers={"User-Agent": "python-site-check"})
    with urllib.request.urlopen(request, timeout=60) as answer:
        return answer.read()


def shell(name, body, folder, version, network):
    for line in body.replace("\\\n", " ").strip().splitlines():
        words = shlex.split(line)
        if words[:4] == ["python", "-m", "pip", "install"]:
            if words[-1] not in ("qrcode-barcode-scanner", f"qrcode-barcode-scanner=={version}"):
                raise Refused(f"{name}: {line!r} does not install qrcode-barcode-scanner {version}")
        elif words[:3] == ["curl", "-fsSL", "-o"] and len(words) == 5 and SAMPLE.match(words[4]):
            tag, path = SAMPLE.match(words[4]).groups()
            if tag != version:
                raise Refused(f"{name}: a sample comes from v{tag}, the package is {version}")
            data = (ROOT / path).read_bytes()
            if network and hashlib.sha256(fetch(words[4])).digest() != hashlib.sha256(data).digest():
                raise Refused(f"{name}: {words[4]} is not the file of this repository")
            (folder / pathlib.PurePath(words[3]).name).write_bytes(data)
        else:
            raise Refused(f"{name}: this command is not checked: {line!r}")


def run_page(name, text, version, network=False):
    """Run the blocks of one page. Returns how many python blocks ran."""
    blocks = [(m[2].strip(), m[3]) for m in FENCE.finditer(text) if not m[2].startswith("{")]
    count, scope, before = 0, {"__name__": "__main__"}, os.getcwd()
    with tempfile.TemporaryDirectory() as temporary:
        os.chdir(temporary)
        try:
            for index, (kind, body) in enumerate(blocks):
                if kind == "sh":
                    shell(name, body, pathlib.Path(temporary), version, network)
                elif kind == "python":
                    printed = io.StringIO()
                    with contextlib.redirect_stdout(printed):
                        exec(compile(body, f"{name} block {index + 1}", "exec"), scope)
                    follows = blocks[index + 1] if index + 1 < len(blocks) else ("", "")
                    expected = follows[1] if follows[0] == "text" else ""
                    if printed.getvalue() != expected:
                        raise Refused(f"{name}, block {index + 1} printed:\n{printed.getvalue()}"
                                      f"the page says:\n{expected}")
                    count += 1
                elif kind != "text" or not index or blocks[index - 1][0] != "python":
                    raise Refused(f"{name}: a {kind or 'bare'} block is not checked")
        finally:
            os.chdir(before)
    return count


def links_of(text):
    return re.findall(r"\]\((https://[^)\s]+)\)", FENCE.sub("", text))


def check_targets(text):
    missing = [url for url in TARGETS if url not in links_of(text)]
    if missing:
        raise Refused("index.md does not link " + ", ".join(missing))


def self_test():
    good = "```python\nprint(1)\n```\n\n```text\n1\n```\n"
    assert run_page("good", good, "0.0.0") == 1
    bad = {
        "a wrong output": good.replace("text\n1", "text\n2"),
        "an output that is not shown": "```python\nprint(1)\n```\n",
        "an unknown block": "```json\n{}\n```\n",
        "an unchecked command": "```sh\nrm -r x\n```\n",
        "another version": "```sh\npython -m pip install qrcode-barcode-scanner==0.0.1\n```\n",
    }
    for label, text in bad.items():
        try:
            run_page("bad", text, "0.0.0")
        except Refused:
            continue
        raise SystemExit(f"self-test: {label} was accepted")
    index = (HERE / "index.md").read_text()
    check_targets(index)
    try:
        check_targets(index.replace(TARGETS[4] + ")", SITE + ")"))
    except Refused:
        print(f"self-test: ok ({len(bad)} refused pages, 1 refused index)")
        return
    raise SystemExit("self-test: a missing link was accepted")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--network", action="store_true")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    import qrcode_barcode_scanner
    version = qrcode_barcode_scanner.__version__
    total = 0
    try:
        check_targets((HERE / "index.md").read_text())
        for page in pages():
            count = run_page(page.name, page.read_text(), version, args.network)
            total += count
            print(f"{page.name}: {count} examples")
        if args.network:
            for url in sorted({url for page in pages() for url in links_of(page.read_text())}):
                fetch(url)
                print("200", url)
    except Refused as error:
        raise SystemExit(f"refused: {error}")
    print(f"{total} examples on {len(pages())} pages gave their exact output with {version}")


if __name__ == "__main__":
    main()
