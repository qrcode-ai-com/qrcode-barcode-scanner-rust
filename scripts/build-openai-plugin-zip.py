#!/usr/bin/env python3
"""Build the ZIP that the OpenAI plugin portal takes for the skills-only route.

  build-openai-plugin-zip.py [--revision REV] --out FILE.zip
  build-openai-plugin-zip.py --self-test

OpenAI takes a local MCP server only from approved partners, so this package holds the skill alone:
the root `plugin.json` of the agent plugin with `requires_local_executor` and a description that
names no server, the skill, the logo and the license, all read from one commit through
`stage-agent-plugin-satellite.py`. The same commit always gives the same bytes. The limits checked
are the ones of https://developers.openai.com/plugins/deploy/submission-errors, "Final directory
submission". Stdlib only. Exit 0 when the package is written, 1 when a limit is passed.
"""
import argparse
import importlib.util
import json
import pathlib
import re
import sys
import tempfile
import zipfile

HERE = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("satellite", HERE / "stage-agent-plugin-satellite.py")
satellite = importlib.util.module_from_spec(spec)
spec.loader.exec_module(satellite)
# The README of the skill is a page for a repository; an agent never reads it.
KEPT = re.compile(r"LICENSE|assets/logo\.svg|skills/(?!.*README\.md$).+")
DESCRIPTION = """\
Give a picture and get the exact text of every QR code and barcode in it: a photo, a screenshot, \
a label, an invoice or a ticket. It reads QR Code, Data Matrix, Aztec, PDF417, EAN, UPC, Code 128 \
and more, names the format of each code, and says how easy a QR code is to scan before you print it.

It is for people who check labels, stock, invoices, tickets or a design, and for developers who \
test the codes they generate.

It runs on your computer and needs Node.js 22 or later. The first scan in a project downloads the \
scanner engine from the npm registry. The scan sends nothing, needs no account and never opens a \
decoded link. It reads PNG, JPEG, WebP and GIF pictures of at most 4096 pixels on each side."""


def package(revision):
    """{path: bytes} of the package for REVISION."""
    files = {path: data for path, data in satellite.staged(revision).items() if KEPT.fullmatch(path)}
    manifest = json.loads(satellite.staged(revision)["plugin.json"])
    openai = manifest["extensions"]["com.openai"]
    openai["requires_local_executor"] = True
    openai["interface"]["longDescription"] = DESCRIPTION
    files["plugin.json"] = (json.dumps(manifest, indent=2, ensure_ascii=False) + "\n").encode()
    return files, manifest


def problems(files, manifest):
    """Every submission limit the package passes."""
    openai = manifest["extensions"]["com.openai"]
    interface = openai["interface"]
    found = []
    for key, limit in (("displayName", 30), ("shortDescription", 30), ("developerName", 80), ("longDescription", 4000)):
        if not 0 < len(interface.get(key, "")) <= limit:
            found.append(f"{key} has {len(interface.get(key, ''))} characters, not 1 to {limit}")
    prompts = interface.get("defaultPrompt", [])
    if len(prompts) > 3 or len(set(prompts)) != len(prompts) or any(not 0 < len(prompt) <= 128 for prompt in prompts):
        found.append("defaultPrompt is not at most 3 different prompts of at most 128 characters")
    if len(interface.get("capabilities", [])) > 20 or any(not 0 < len(item) <= 120 for item in interface.get("capabilities", [])):
        found.append("capabilities are not at most 20 labels of at most 120 characters")
    for key in ("websiteURL", "supportURL", "privacyPolicyURL", "termsOfServiceURL"):
        if not re.fullmatch(r"https://\S{1,1016}", interface.get(key, "")):
            found.append(f"{key} is not an HTTPS address")
    for key in ("logo", "composerIcon"):
        if interface.get(key, "").removeprefix("./") not in files:
            found.append(f"{key} names a file that is not in the package")
    if openai.get("requires_local_executor") is not True:
        found.append("requires_local_executor is not true")
    if any(path.endswith(("mcp.json", "hooks.json", ".app.json")) for path in files):
        found.append("the package holds a server, a hook or an app")
    if not any(re.fullmatch(r"skills/[^./][^/]*/SKILL\.md", path) for path in files):
        found.append("the package holds no skill")
    return found


def write(files, out):
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as archive:
        for path, data in sorted(files.items()):
            entry = zipfile.ZipInfo(path, (1980, 1, 1, 0, 0, 0))
            entry.compress_type, entry.external_attr = zipfile.ZIP_DEFLATED, 0o100644 << 16
            archive.writestr(entry, data)


def self_test():
    files, manifest = package("HEAD")
    failures = [f"HEAD: {problem}" for problem in problems(files, manifest)]
    interface = manifest["extensions"]["com.openai"]["interface"]
    for name, change in (("a long subtitle", lambda: interface.update(shortDescription="x" * 31)),
                         ("a missing icon", lambda: files.pop("assets/logo.svg")),
                         ("a local server", lambda: files.update({"mcp.json": b"{}"}))):
        before = len(problems(files, manifest))
        change()
        if len(problems(files, manifest)) <= before:
            failures.append(f"{name} was accepted")
    with tempfile.TemporaryDirectory() as box:
        one, two = pathlib.Path(box, "one.zip"), pathlib.Path(box, "two.zip")
        for out in (one, two):
            write(package("HEAD")[0], out)
        if one.read_bytes() != two.read_bytes():
            failures.append("the same commit gave two different packages")
    for failure in failures:
        print(f"SELF-TEST FAILED · {failure}", file=sys.stderr)
    print(f"self-test: {'FAILED' if failures else 'ok'} (the package of HEAD, 3 refused packages, the same bytes twice)")
    return 1 if failures else 0


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--revision", default="HEAD")
    parser.add_argument("--out")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if not args.out:
        parser.error("--out is required")
    try:
        files, manifest = package(args.revision)
    except satellite.Refused as error:
        print(f"refused: {error}", file=sys.stderr)
        return 1
    found = problems(files, manifest)
    for problem in found:
        print(f"refused: {problem}", file=sys.stderr)
    if found:
        return 1
    write(files, args.out)
    print(f"wrote {args.out} · {len(files)} files, {pathlib.Path(args.out).stat().st_size} bytes, version {manifest['version']}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
