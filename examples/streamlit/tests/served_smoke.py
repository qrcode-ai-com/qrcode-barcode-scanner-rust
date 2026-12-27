"""Serve the app the way Streamlit Community Cloud starts it, then scan through it.

    python examples/streamlit/tests/served_smoke.py [--port 8501] [--wait 90]

Run it from the root of the repository with the interpreter of the environment that installed
`examples/streamlit/requirements.txt` and `examples/streamlit/tests/requirements.txt`. It:

  1. lists every file of the repository (outside `.git`) with its size and modification time;
  2. starts `python -m streamlit run examples/streamlit/streamlit_app.py --server.headless true`
     from the repository root, as Community Cloud does, on 127.0.0.1:PORT;
  3. waits until `/_stcore/health` answers `ok`, then fetches `/` and checks that it is the
     Streamlit page, with the app's own static bundle;
  4. visits the page once for each language of texts/, over the connection a browser opens: the
     title in the language, our icon in the browser tab, the exact codes of the first picture, and
     the nine pages of QR Code AI in that language. A last visit names no language and says that
     its browser speaks one;
  5. runs the app's tests with Streamlit's test runner. With QRSCAN_ACCEPTANCE_IMAGE and
     QRSCAN_ACCEPTANCE_DIR set (scripts/python-host-consumer.py sets both), the acceptance test
     uploads the fixture through the app's own file input in the fast, frame and full profiles
     and writes the three reports;
  6. lists the repository again: a scan must have left no file behind, and the server's log must
     hold no traceback;
  7. stops the server, whatever happened before.

It needs the standard library and what Streamlit installs. Exit 0 when every step passes, 1 when one fails, 2 for usage.
"""
import argparse
import json
import os
import pathlib
import re
import signal
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parents[3]
ENTRYPOINT = "examples/streamlit/streamlit_app.py"
TESTS = "examples/streamlit/tests"
TEXTS = ROOT / "examples/streamlit/texts"
ICON = ROOT / "examples/streamlit/media/icon.png"
# The country of a language, when it does not have the same two letters.
COUNTRY = {"af": "ZA", "ar": "AE", "ca": "ES", "cs": "CZ", "da": "DK", "el": "GR", "en": "US", "he": "IL", "hi": "IN",
           "ja": "JP", "ko": "KR", "ms": "MY", "nb": "NO", "sl": "SI", "sr": "RS", "sv": "SE", "ta": "IN", "uk": "UA",
           "vi": "VN"}
SITE_LINK = re.compile(r"\]\((https://qrcode-ai\.com/[^)]+)\)")


class Failed(Exception):
    pass


def tree(root):
    """{relative path: (size, mtime_ns)} of every file of the checkout, .git left out."""
    out = {}
    for path in root.rglob("*"):
        relative = path.relative_to(root)
        if relative.parts[0] == ".git" or not path.is_file():
            continue
        stat = path.stat()
        out[relative.as_posix()] = (stat.st_size, stat.st_mtime_ns)
    return out


def get(url, timeout=5):
    with urllib.request.urlopen(url, timeout=timeout) as response:  # noqa: S310 - a local http address
        return response.status, response.read().decode("utf-8", "replace")


def wait_healthy(base, server, wait):
    deadline = time.monotonic() + wait
    while time.monotonic() < deadline:
        if server.poll() is not None:
            raise Failed(f"the server stopped with exit {server.returncode} before it was healthy")
        try:
            status, body = get(f"{base}/_stcore/health")
            if status == 200 and body.strip() == "ok":
                return
        except (OSError, urllib.error.URLError):
            pass
        time.sleep(0.5)
    raise Failed(f"/_stcore/health did not answer ok within {wait} s")


def check_page(base):
    status, page = get(f"{base}/")
    if status != 200:
        raise Failed(f"/ answered HTTP {status}")
    for needle in ('<div id="root"', "<title>Streamlit</title>", "./static/js/"):
        if needle not in page:
            raise Failed(f"/ is not the Streamlit page: no {needle!r}")
    return len(page)


def check_icon(port, icon):
    """Streamlit passes on a path that it cannot read, and the tab then has no picture: read what it serves."""
    if not icon.startswith("/media/"):
        raise Failed(f"the browser tab shows {icon!r}, not our icon")
    with urllib.request.urlopen(f"http://127.0.0.1:{port}{icon}", timeout=5) as response:  # noqa: S310 - a local http address
        if response.read() != ICON.read_bytes():
            raise Failed(f"the browser tab shows another picture than {ICON.name}: {icon}")


def visit(port, query="", locale="", wait=120.0):
    """(browser tab, title, texts with links, codes) of the page, as the server sends them to a browser."""
    from streamlit.proto.BackMsg_pb2 import BackMsg
    from streamlit.proto.ForwardMsg_pb2 import ForwardMsg
    from websockets.sync.client import connect

    ask = BackMsg()
    ask.rerun_script.query_string = query
    ask.rerun_script.context_info.locale = locale
    tab, title, texts, codes = "", "", [], []
    deadline = time.monotonic() + wait
    with connect(f"ws://127.0.0.1:{port}/_stcore/stream", subprotocols=["streamlit"], max_size=None) as page:
        page.send(ask.SerializeToString())
        while True:
            try:
                message = ForwardMsg.FromString(page.recv(timeout=max(0.1, deadline - time.monotonic())))
            except TimeoutError:
                raise Failed(f"the page ?{query} is not complete after {wait:.0f} s") from None
            kind = message.WhichOneof("type")
            if kind == "script_finished":
                return tab, title, texts, codes
            if kind == "page_config_changed":
                tab = message.page_config_changed.title or tab
                check_icon(port, message.page_config_changed.favicon)
            if kind != "delta" or message.delta.WhichOneof("type") != "new_element":
                continue
            element = message.delta.new_element
            shown = element.WhichOneof("type")
            if shown == "exception":
                raise Failed(f"the page shows an error: {element.exception.type} {element.exception.message}")
            if shown == "heading":
                title = title or element.heading.body
            elif shown == "markdown":
                texts.append(element.markdown.body)
            elif shown == "code":
                codes.append(element.code.code_text)


def check_languages(port):
    """Each language once by its address, then one by the language of the browser."""
    pages = json.loads((ROOT / "scripts/site-pages.json").read_text(encoding="utf-8"))["languages"]
    for path in sorted(TEXTS.glob("*.json")):
        name = path.stem
        words = json.loads(path.read_text(encoding="utf-8"))
        # The website adds a country: fr is fr-FR, pt-BR is itself, English is en-US, and it writes no for nb.
        locale = name if "-" in name else f"{name}-{COUNTRY.get(name, name.upper())}"
        site = locale.replace("nb-", "no-")
        # A language that has no photos of its own yet shows the English ones.
        scenes = ROOT / "docs/assets/scenes" / name.lower() / "scenes.json"
        if not scenes.is_file():
            scenes = ROOT / "docs/assets/scenes/scenes.json"
        [parcel] = [scene for scene in json.loads(scenes.read_text(encoding="utf-8"))["scenes"]
                    if scene["name"] == "parcel"]
        for query, browser in ((f"lang={name.lower()}", "en-US"), ("", locale)):
            tab, title, texts, codes = visit(port, query, browser)
            where = f"?{query}" if query else f"a browser in {browser}"
            if (tab, title) != (words["tab_title"], words["title"]):
                raise Failed(f"{where}: the page is titled {title!r}, its tab {tab!r}")
            expected = [code["text"] for code in parcel["codes"]]
            if sorted(codes[:len(expected)]) != sorted(expected):
                raise Failed(f"{where}: the first picture gives {codes[:len(expected)]}, not {expected}")
            linked = {link for text in texts for link in SITE_LINK.findall(text)}
            missing = set(pages[site].values()) - linked
            foreign = {link for link in linked if link.split("/")[3] != site}
            if missing or foreign:
                raise Failed(f"{where}: no link to {sorted(missing)}, links in another language {sorted(foreign)}")
        print(f"ok    {name}: {title} · {' · '.join(expected)} · {len(linked)} pages in {site}", flush=True)


def stop(server):
    if server.poll() is not None:
        return
    server.send_signal(signal.SIGINT if os.name != "nt" else signal.CTRL_BREAK_EVENT)
    try:
        server.wait(timeout=15)
    except subprocess.TimeoutExpired:
        server.kill()
        server.wait(timeout=15)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--port", type=int, default=8501)
    parser.add_argument("--wait", type=float, default=90.0)
    args = parser.parse_args(argv)
    if pathlib.Path.cwd().resolve() != ROOT:
        print(f"served_smoke: run it from the repository root, {ROOT}", file=sys.stderr)
        return 2
    base = f"http://127.0.0.1:{args.port}"
    env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
    before = tree(ROOT)
    log = tempfile.NamedTemporaryFile(prefix="streamlit-served-", suffix=".log", delete=False)
    command = [sys.executable, "-m", "streamlit", "run", ENTRYPOINT, "--server.headless", "true",
               "--server.address", "127.0.0.1", "--server.port", str(args.port)]
    print("$ " + " ".join(command), flush=True)
    server = subprocess.Popen(command, cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT,
                              **({"creationflags": subprocess.CREATE_NEW_PROCESS_GROUP} if os.name == "nt" else {}))
    code = 1
    try:
        wait_healthy(base, server, args.wait)
        print(f"ok    {base}/_stcore/health answers ok")
        size = check_page(base)
        print(f"ok    {base}/ is the Streamlit page ({size} bytes)")
        check_languages(args.port)
        tests = subprocess.run([sys.executable, "-m", "pytest", "-q", "-p", "no:cacheprovider", TESTS],
                               cwd=ROOT, env=env)
        if tests.returncode != 0:
            raise Failed(f"the app's tests failed (exit {tests.returncode})")
        print("ok    the app's tests pass")
        status, body = get(f"{base}/_stcore/health")
        if (status, body.strip()) != (200, "ok"):
            raise Failed("the server is no longer healthy after the scans")
        after = tree(ROOT)
        changed = sorted(path for path in set(before) | set(after) if before.get(path) != after.get(path))
        if changed:
            raise Failed(f"the scans left {len(changed)} file(s) in the repository: {changed[:10]}")
        print(f"ok    the repository holds the same {len(after)} files, unchanged")
        code = 0
    except Failed as error:
        print(f"FAIL  {error}", file=sys.stderr)
    finally:
        stop(server)
        log.close()
        text = pathlib.Path(log.name).read_text(encoding="utf-8", errors="replace")
        os.unlink(log.name)
    print("--- server log\n" + text, flush=True)
    if "Traceback (most recent call last)" in text:
        print("FAIL  the server log holds a traceback", file=sys.stderr)
        code = 1
    return code


if __name__ == "__main__":
    sys.exit(main())
