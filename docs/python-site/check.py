#!/usr/bin/env python3
"""Run every example of the Python documentation site and compare its exact output.

Each page is one session: its blocks run in order, in a new folder, and share their variables.
  sh      `python -m pip install` of the scanner, with or without its version, and of Pillow, or
          `curl` of a picture of docs/assets on main; it is copied from this checkout, or really
          downloaded with --network. A CI run asks for its own commit ($GITHUB_SHA) instead of main,
          so a pull request can show a picture that main does not hold yet
  python  executed; the text block that follows is its exact output
  text    the output of the python block before it
Any other block is refused, so no example can stay outside this check. So is an <img> tag outside
index.md: each page is a folder of the site, where its address would lead nowhere. Use {image}.

    check.py --clean        give each page a new environment that holds only what the page installs,
                            at the versions of requirements-examples.txt
    check.py                run the pages with the packages of this environment
    check.py --network      also download each sample and request every link
    check.py --self-test    a wrong output, an unknown block, a lost picture and a missing link
                            are refused
"""
import argparse
import contextlib
import hashlib
import io
import os
import pathlib
import re
import shlex
import subprocess
import sys
import tempfile
import urllib.request
import venv

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
SITE = "https://qrcode-ai.com/en-US/"
TARGETS = [SITE.rstrip("/")] + [SITE + path for path in (
    "qr-code-scanner", "barcode-scanner", "qr-code-generator", "barcode-generator",
    "qr-code-generator/link", "barcode-generator/code-128", "qr-code-scanner/app",
    "barcode-scanner/app", "qr-code-scanner/sdk/python", "barcode-scanner/sdk/python")]
PIP = ["python", "-m", "pip", "install"]
VERSIONS = HERE / "requirements-examples.txt"
# A photographed scene or object of main, never a bare code of fixtures/. A published picture keeps its
# bytes: another picture takes a new name.
SAMPLE = re.compile(r"(https://raw\.githubusercontent\.com/qrcode-ai-com/qrcode-barcode-scanner-rust/)main/"
                    r"(docs/assets/(?:scenes|samples|readme/objects)/[\w-]+\.jpg)$")
FENCE = re.compile(r"^(`{3,})([^\n`]*)\n(.*?)^\1[ \t]*$", re.M | re.S)


class Refused(Exception):
    """An example or a link that does not hold."""


def pages():
    return sorted(path for path in HERE.glob("*.md") if path.name != "LISTING.md")


def fetch(url):
    request = urllib.request.Request(url, headers={"User-Agent": "python-site-check"})
    with urllib.request.urlopen(request, timeout=60) as answer:
        return answer.read()


def commands(body):
    return [shlex.split(line) for line in body.replace("\\\n", " ").strip().splitlines()]


def blocks_of(text):
    return [(m[2].strip(), m[3]) for m in FENCE.finditer(text) if not m[2].startswith("{")]


def shell(name, body, folder, version, network):
    allowed = {"--only-binary=:all:", "qrcode-barcode-scanner", f"qrcode-barcode-scanner=={version}", "pillow"}
    for words in commands(body):
        line = shlex.join(words)
        if words[:4] == PIP:
            if not words[4:] or not set(words[4:]) <= allowed:
                raise Refused(f"{name}: {line!r} installs something else than qrcode-barcode-scanner {version}")
        elif words[:3] == ["curl", "-fsSL", "-o"] and len(words) == 5 and SAMPLE.match(words[4]):
            base, path = SAMPLE.match(words[4]).groups()
            data = (ROOT / path).read_bytes()
            address = f"{base}{os.environ.get('GITHUB_SHA', 'main')}/{path}"
            if network and hashlib.sha256(fetch(address)).digest() != hashlib.sha256(data).digest():
                raise Refused(f"{name}: {words[4]} is not the file of this repository")
            (folder / pathlib.PurePath(words[3]).name).write_bytes(data)
        else:
            raise Refused(f"{name}: this command is not checked: {line!r}")


def run_page(name, text, version, network=False):
    """Run the blocks of one page. Returns how many python blocks ran."""
    if name != "index.md" and "<img" in FENCE.sub("", text):
        raise Refused(f"{name}: an <img> tag, whose picture is lost on this page: use {{image}}")
    blocks = blocks_of(text)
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


def run_clean(page, network):
    """Run one page in a new environment, with only the packages its own commands install."""
    installs = [words[4:] for kind, body in blocks_of(page.read_text()) if kind == "sh"
                for words in commands(body) if words[:4] == PIP]
    if not installs:
        raise Refused(f"{page.name} does not say what to install")
    with tempfile.TemporaryDirectory() as temporary:
        venv.create(temporary, with_pip=True)
        python = pathlib.Path(temporary, "Scripts/python.exe" if os.name == "nt" else "bin/python")
        for packages in installs:
            subprocess.run([python, "-m", "pip", "install", "--quiet", "--disable-pip-version-check",
                            "--only-binary=:all:", "--constraint", VERSIONS, *packages], check=True)
        if subprocess.run([python, __file__, "--page", page.name, *(["--network"] if network else [])]).returncode:
            raise Refused(f"{page.name} does not run with only what it installs")


def links_of(text):
    return re.findall(r"\]\((https://[^)\s]+)\)", FENCE.sub("", text))


def check_targets(text):
    missing = [url for url in TARGETS if url not in links_of(text)]
    if missing:
        raise Refused("index.md does not link " + ", ".join(missing))


def assistants():
    """The nine addresses of the Ask AI block. They turn away every automatic reader, so they are
    compared with the source of the block instead of being requested."""
    sys.path.insert(0, str(ROOT / "scripts"))
    from readme_actions import PROVIDERS
    return {base for _, _, base, _ in PROVIDERS}


def requested(links, bases):
    return sorted({url for url in links if url.split("?")[0] not in bases})


def self_test():
    good = "```python\nprint(1)\n```\n\n```text\n1\n```\n"
    assert run_page("good", good, "0.0.0") == 1
    bad = {
        "a wrong output": good.replace("text\n1", "text\n2"),
        "an output that is not shown": "```python\nprint(1)\n```\n",
        "a lost picture": '<img src="_static/a.webp">\n',
        "an unknown block": "```json\n{}\n```\n",
        "an unchecked command": "```sh\nrm -r x\n```\n",
        "another version": "```sh\npython -m pip install qrcode-barcode-scanner==0.0.1\n```\n",
        "a picture of another branch": "```sh\ncurl -fsSL -o a.jpg https://raw.githubusercontent.com/qrcode-ai-com/"
                                       "qrcode-barcode-scanner-rust/draft/docs/assets/scenes/parcel.jpg\n```\n",
        "a bare test code": "```sh\ncurl -fsSL -o a.png https://raw.githubusercontent.com/qrcode-ai-com/"
                            "qrcode-barcode-scanner-rust/main/fixtures/symbology/ean13.png\n```\n",
        "another package": "```sh\npython -m pip install qrcode-barcode-scanner other\n```\n",
    }
    for label, text in bad.items():
        try:
            run_page("bad", text, "0.0.0")
        except Refused:
            continue
        raise SystemExit(f"self-test: {label} was accepted")
    index = (HERE / "index.md").read_text()
    check_targets(index)
    bases = assistants()
    if {url.split("?")[0] for url in links_of(index)} & bases != bases:
        raise SystemExit("self-test: index.md does not link the nine assistants")
    other = "https://chatgpt.com.example.org/?q=a"
    if requested([*bases, next(iter(bases)) + "?q=a", other, SITE], bases) != sorted([other, SITE]):
        raise SystemExit("self-test: a link that is not an assistant was not requested")
    try:
        check_targets(index.replace(SITE + "qr-code-generator/link)", SITE + ")"))
    except Refused:
        print(f"self-test: ok ({len(bad)} refused pages, 1 refused index)")
        return
    raise SystemExit("self-test: a missing link was accepted")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--network", action="store_true")
    parser.add_argument("--clean", action="store_true")
    parser.add_argument("--page", help="run one page, such as frames.md")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    chosen = [page for page in pages() if args.page in (None, page.name)]
    if not chosen:
        parser.error(f"no page {args.page}")
    try:
        if args.clean:
            for page in chosen:
                run_clean(page, args.network)
        else:
            import qrcode_barcode_scanner
            version = qrcode_barcode_scanner.__version__
            for page in chosen:
                count = run_page(page.name, page.read_text(), version, args.network)
                print(f"{page.name}: {count} examples gave their exact output with {version}", flush=True)
        if args.page is None:
            check_targets((HERE / "index.md").read_text())
            if args.network:
                for url in requested([url for page in chosen for url in links_of(page.read_text())], assistants()):
                    fetch(url)
                    print("200", url)
    except Refused as error:
        raise SystemExit(f"refused: {error}")
    if args.page is None:
        print(f"{len(chosen)} pages gave the exact output they show")


if __name__ == "__main__":
    main()
