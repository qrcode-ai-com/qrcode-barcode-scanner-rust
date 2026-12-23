#!/usr/bin/env python3
"""Compare the public Pen with this folder, or bring it up to date, through CodePen's REST API.

  update-pen.py            say what differs; exit 1 when something does
  update-pen.py --try      build the files of this folder on CodePen without saving them
  update-pen.py --publish  save the files as one version, then the title, the description and the tags

The program needs an API key of the account that owns the Pen, in CODEPEN_API_KEY: on codepen.io,
Settings, API, Generate API Key. A Free account has the API too. A key acts on the whole account, so
keep it in a password manager and never in a file of this repository. The program never prints it.

--publish first asks the site of examples/web-vite for each picture the Pen shows, and stops when one
is not there yet. It sends the version it compared with, so CodePen refuses the write when somebody
saved the Pen in between. The address of the Pen does not change, and CodePen keeps the older
versions. Read on https://api.codepen.io/openapi.json on 22 December 2026. Stdlib only.
"""
import argparse
import importlib.util
import json
import os
import pathlib
import re
import sys
import urllib.error
import urllib.request

FOLDER = pathlib.Path(__file__).resolve().parent
PICTURES = FOLDER.parent / "web-vite/public/scenes"
PEN = "01a2554d-d926-758a-bc4e-0a376ed5cd69"
API = "https://api.codepen.io"
FILES = ("index.html", "style.css", "script.js")
# CodePen takes five tags at most.
TAGS = ["qr-code", "barcode", "scanner", "webassembly", "javascript"]


def details():
    """The title, the description and the tags of the Pen; the first two as build-prefill.py has them."""
    spec = importlib.util.spec_from_file_location("build_prefill", FOLDER / "build-prefill.py")
    prefill = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(prefill)
    pen = prefill.payload()
    return {"title": pen["title"], "description": pen["description"], "tags": TAGS}


def call(method, path, key, body=None):
    request = urllib.request.Request(
        os.environ.get("CODEPEN_API", API) + path, method=method,
        data=None if body is None else json.dumps(body).encode("utf-8"),
        headers={"Authorization": f"Bearer {key}", "Content-Type": "application/json",
                 "User-Agent": "qrcode-barcode-scanner-demos"})
    try:
        with urllib.request.urlopen(request, timeout=100) as answer:
            return json.load(answer)
    except urllib.error.HTTPError as error:
        try:
            said = json.load(error)
        except ValueError:
            said = {}
        raise SystemExit(f"CodePen answered HTTP {error.code} to {method} {path}: "
                         f"{said.get('code', '')} {said.get('message', said.get('error', ''))}".rstrip())
    except urllib.error.URLError as error:
        raise SystemExit(f"CodePen did not answer {method} {path}: {error.reason}")


def differences(key):
    """What the Pen has that this folder has not, and the version that was read."""
    pen = call("GET", f"/v2/pens/{PEN}", key)
    if pen["editor"] != "V2" or pen["saved_version"] is None:
        raise SystemExit("This Pen was made in the classic editor, which the API only reads: update it by hand.")
    saved = {file["path"].lstrip("/"): file["content"] for file in call("GET", f"/v2/pens/{PEN}/files", key)}
    found = [f"{name}: {'not in the Pen' if name not in saved else 'other text'}" for name in FILES
             if saved.get(name) != (FOLDER / name).read_text(encoding="utf-8")]
    found += [f"{name}: in the Pen only" for name in sorted(set(saved) - set(FILES))]
    for name, value in details().items():
        # The description comes back without its last line break, and the tags in an order of their own.
        same = sorted(pen[name]) == sorted(value) if name == "tags" else pen[name].strip() == value.strip()
        if not same:
            found.append(f"{name}: other text")
    if pen["access"] != "Public":
        found.append(f"access: {pen['access']}, a visitor needs Public")
    return found, pen


def missing_pictures():
    """The pictures of the Pen that the site does not serve as they are in this checkout."""
    script = (FOLDER / "script.js").read_text(encoding="utf-8")
    site, date = re.search(r"'(https://[^']+/scenes/)(\d{4}-\d{2}-\d{2})/'", script).groups()
    wrong = []
    for file in sorted((PICTURES / date).iterdir()):
        address = f"{site}{date}/{file.name}"
        try:
            with urllib.request.urlopen(address, timeout=30) as answer:
                if answer.read() == file.read_bytes():
                    continue
        except OSError:
            pass
        wrong.append(address)
    return wrong


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    choice = parser.add_mutually_exclusive_group()
    choice.add_argument("--try", dest="attempt", action="store_true")
    choice.add_argument("--publish", action="store_true")
    args = parser.parse_args()
    key = os.environ.get("CODEPEN_API_KEY", "")
    if not key:
        raise SystemExit("Put an API key of the Pen's account in CODEPEN_API_KEY: codepen.io, Settings, API.")
    found, pen = differences(key)
    print("\n".join(f"differs  {line}" for line in found) or "same     the Pen holds the files and the texts of this folder")
    if not args.attempt and not args.publish:
        return 1 if found else 0
    if args.publish:
        wrong = missing_pictures()
        if wrong:
            print("The site does not serve these pictures yet, so the Pen would show none of them. Wait for the green "
                  "run of pages.yml:\n" + "\n".join(wrong), file=sys.stderr)
            return 1
    written = call("PUT", f"/v2/pens/{PEN}/files", key, {
        "files": [{"path": name, "content": (FOLDER / name).read_text(encoding="utf-8")} for name in FILES],
        "expected_version_id": pen["saved_version"]["id"], "wait": 75, "dry_run": args.attempt})
    build = written["build"] or {}
    for one in build.get("errors") or []:
        print(f"error    {one['path'] or ''} {one['message']}", file=sys.stderr)
    if build.get("status") != "Success":
        print(f"The build of the Pen is {build.get('status', 'unknown')}: open {pen['urls']['editor']}", file=sys.stderr)
        return 1
    if args.attempt:
        print("built    the files of this folder build on CodePen; nothing was saved")
        return 0
    call("PATCH", f"/v2/pens/{PEN}", key, details())
    left, pen = differences(key)
    print("\n".join(f"differs  {line}" for line in left) or f"saved    {pen['urls']['editor']}")
    print(f"look     {pen['urls']['preview']}")
    return 1 if left else 0


if __name__ == "__main__":
    sys.exit(main())
