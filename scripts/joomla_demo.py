#!/usr/bin/env python3
"""What a Joomla page holds of our published module, read from its package and without a Joomla site.

  joomla_demo.py download --out FILE
  joomla_demo.py markup --module PACKAGE.zip [--language TAG] [--id NUMBER]

The module scans in the visitor's browser. Joomla writes its markup once, two tags in the head of the
page and one block, and nothing of the module calls Joomla again. scripts/stage-publisher-site.py uses
this program to put those bytes, and the module's own files, on a page of the publisher site.

`download` fetches the package that integrations/joomla/updates.xml names, the one every site updates
from, and refuses another file. `markup` prints as JSON the tags and the block that a new module shows,
with its default settings, on a site in the language TAG.

The block is the package's own layout, tmpl/default.php. This program knows the few PHP expressions
that the layout uses and stops on any other one, so that a change of the layout is seen and never
imitated. integrations/joomla/test/joomla.mjs compares the answer with what a real Joomla site writes.
Exit 0 when the step passes, 1 when it fails, 2 for usage. Stdlib only.
"""
import argparse
import hashlib
import html
import io
import json
import pathlib
import re
import sys
import urllib.request
import zipfile
import zlib
from xml.etree import ElementTree

from satellite_stage import ROOT, Refused

NAME = "joomla_demo"
UPDATES = "integrations/joomla/updates.xml"
MODULE = "mod_qrcodebarcodescanner"
INNER = f"packages/{MODULE}.zip"  # the package holds the module as a second ZIP
KEY = "MOD_QRCODEBARCODESCANNER_"
MEDIA = f"media/{MODULE}"  # where Joomla puts the files of the module's media/ folder, and serves them
ENGINE = "vendor/qrcode-barcode-scanner-wasm/build-info.json"
ENGLISH = "en-GB"  # Joomla reads it first, then the language of the page over it
LARGEST = 20_000_000  # bytes of one package once open: it holds about 4 MB
# The statements before the markup. Two of them hold names, which this program reads.
STATEMENTS = [re.compile(pattern) for pattern in (
    r"\\defined\('_JEXEC'\) or die", r"use Joomla\\CMS\\Language\\Text",
    r"\$wa = \$app->getDocument\(\)->getWebAssetManager\(\)",
    rf"\$wa->getRegistry\(\)->addExtensionRegistryFile\('{MODULE}'\)",
    r"\$wa->useStyle\('(?P<style>[\w.]+)'\)->useScript\('(?P<script>[\w.]+)'\)",
    r"\$e = static fn \(string \$value\): string => htmlspecialchars\(\$value, ENT_QUOTES, 'UTF-8'\)",
    r"\$id = \$scanner\['id'\]",
    rf"\$profiles = \[(?P<profiles>(?: '\w+' => Text::_\('{KEY}\w+'\),)+ \]?)\]?")]
SCRIPT = re.compile(r"<\?php\s(.*?)\s*\?>\n?", re.S)  # PHP leaves out the line break that follows a closing tag


def published(updates):
    """The version, the address and the SHA-256 of the package that the update file names."""
    try:
        update = ElementTree.fromstring(updates).find("update")
        release = {"version": update.findtext("version"), "url": update.findtext("downloads/downloadurl").strip(),
                   "sha256": update.findtext("sha256")}
        release["page"] = release["url"].rsplit("/", 1)[0].replace("/releases/download/", "/releases/tag/")  # of the GitHub release
    except (ElementTree.ParseError, AttributeError) as error:
        raise Refused(f"{UPDATES} does not name a published package") from error
    if not re.fullmatch(r"\d+\.\d+\.\d+", release["version"] or "") or not re.fullmatch(r"[0-9a-f]{64}", release["sha256"] or ""):
        raise Refused(f"{UPDATES} does not name a published package")
    return release


def opened(data):
    """The files of one ZIP, by path."""
    try:
        with zipfile.ZipFile(io.BytesIO(data)) as bundle:
            members = [member for member in bundle.infolist() if not member.is_dir()]
            for member in members:
                if not re.fullmatch(r"(?:[\w-][\w.-]*/)*[\w-][\w.-]*", member.filename, re.ASCII):
                    raise Refused(f"the package holds an unsafe path: {member.filename}")
            if sum(member.file_size for member in members) > LARGEST or len({m.filename for m in members}) != len(members):
                raise Refused("the package holds too much, or one path twice")
            return {member.filename: bundle.read(member) for member in members}
    except (zipfile.BadZipFile, zlib.error, NotImplementedError, RuntimeError, EOFError) as error:
        raise Refused(f"the module is not a ZIP package: {error}") from error


def escape(text):
    """TEXT as PHP's htmlspecialchars writes it with ENT_QUOTES."""
    return html.escape(text).replace("&#x27;", "&#039;")


class Module:
    """The module of one package: its files, its languages and the markup of a page."""

    def __init__(self, package, release=None):
        """Open PACKAGE, the bytes of the ZIP. With RELEASE, from `published`, refuse any other file."""
        self.package, self.release = package, release
        digest = hashlib.sha256(package).hexdigest()
        if release and digest != release["sha256"]:
            raise Refused(f"the module is not the published package: sha256 {digest}, {UPDATES} names {release['sha256']}")
        outer = opened(package)
        if INNER not in outer:
            raise Refused(f"the package holds no {INNER}")
        self.files = opened(outer[INNER])
        self.version = ElementTree.fromstring(self.text(f"{MODULE}.xml")).findtext("version")
        if release and self.version != release["version"]:
            raise Refused(f"the package holds the module {self.version}, {UPDATES} names {release['version']}")
        self.engine = json.loads(self.text(f"media/{ENGINE}"))
        self.languages = sorted(path.split("/")[1] for path in self.files if re.fullmatch(rf"language/[\w-]+/{MODULE}\.ini", path))
        self.texts, self.blocks = {}, {}

    def distinct_languages(self):
        """The languages without the regional ones that repeat another, as de-AT repeats de-DE."""
        first = {}
        for tag in sorted(self.languages, key=lambda tag: (tag.split("-")[0].upper() != tag.split("-")[1], tag)):
            first.setdefault(json.dumps(self.strings(tag), sort_keys=True), tag)
        return sorted(first.values())

    def text(self, path):
        try:
            return self.files[path].decode()
        except KeyError as error:
            raise Refused(f"the module holds no {path}") from error

    def media(self):
        """The files of the module that a page loads, by the path at which Joomla serves them."""
        return {f"{MEDIA}/{path.removeprefix('media/')}": data for path, data in self.files.items()
                if path.startswith("media/") and path != "media/joomla.asset.json"}

    def strings(self, tag):
        """The texts of the module on a site in the language TAG, by key."""
        if tag not in self.languages:
            raise Refused(f"the module has no language {tag}")
        if tag not in self.texts:
            found = {} if tag == ENGLISH else dict(self.strings(ENGLISH))
            for line in self.text(f"language/{tag}/{MODULE}.ini").splitlines():
                entry = re.fullmatch(r'([A-Z0-9_]+)="([^"\\]*)"', line)
                if entry:
                    found[entry[1]] = entry[2]
                elif line.strip() and not line.startswith(";"):
                    raise Refused(f"a line of the language {tag} that this program cannot read: {line}")
            self.texts[tag] = found
        return self.texts[tag]

    def string(self, tag, key):
        try:
            return self.strings(tag)[key]
        except KeyError as error:
            raise Refused(f"the language {tag} has no {key}") from error

    def script_texts(self, tag):
        """What the Dispatcher passes to the script of the module, from its own lists."""
        source = self.text("src/Dispatcher/Dispatcher.php")
        lists = dict(re.findall(r"const (KINDS|TEXTS) = \[([^\]]*)\]", source))
        last = re.search(r"const COUNTS = (\d+);", source)
        if set(lists) != {"KINDS", "TEXTS"} or not last:
            raise Refused("the Dispatcher of the module has other lists than this program knows")
        names = {name: re.findall(r"'(\w+)'", text) for name, text in lists.items()}
        texts = {name: self.string(tag, f"{KEY}JS_{name.upper()}") for name in names["TEXTS"]}
        # As Text::plural does: the text of that number where the language has one, else the general one.
        texts["counts"] = [(self.strings(tag).get(f"{KEY}JS_COUNT_{count}") or self.string(tag, f"{KEY}JS_COUNT")).replace("%d", str(count))
                           for count in range(1, int(last[1]) + 1)]
        texts["kinds"] = {name: self.string(tag, f"{KEY}KIND_{name.upper()}") for name in names["KINDS"]}
        return texts

    def head(self):
        """What the code before the markup of the layout names: the two assets and the reading modes."""
        first = SCRIPT.match(self.text("tmpl/default.php"))
        if not first:
            raise Refused("the layout of the module does not start with its code")
        named = {}
        for statement in re.sub(r"/\*.*?\*/", "", first[1], flags=re.S).split(";"):
            words = " ".join(statement.split())
            known = next((found for pattern in STATEMENTS if (found := pattern.fullmatch(words))), None)
            if words and not known:
                raise Refused(f"the layout has a statement that this program does not know: {words}")
            named.update(known.groupdict() if known else {})
        if set(named) != {"style", "script", "profiles"}:
            raise Refused("the layout does not name its stylesheet, its script and its reading modes")
        return first.end(), named

    def tags(self):
        """The two tags that Joomla writes in the head of the page: the stylesheet, then the script."""
        named = self.head()[1]
        assets = {asset["name"]: asset for asset in json.loads(self.text("media/joomla.asset.json"))["assets"]}
        written = []
        for kind, folder in (("style", "css"), ("script", "js")):
            asset = dict(assets.get(named[kind], {}))
            uri, version, attributes = asset.pop("uri", ""), asset.pop("version", ""), asset.pop("attributes", {})
            file = uri.removeprefix(f"{MODULE}/")
            if asset != {"name": named[kind], "type": kind} or f"{MEDIA}/{folder}/{file}" not in self.media() \
                    or attributes != ({"type": "module"} if kind == "script" else {}) or version != self.version:
                raise Refused(f"joomla.asset.json describes the {kind} {named[kind]} in another way than this program knows")
            address = f"/{MEDIA}/{folder}/{file}?{version}"
            written.append(f'<link href="{address}" rel="stylesheet">' if kind == "style" else f'<script src="{address}" type="module"></script>')
        return written

    def markup(self, tag=ENGLISH, number=1):
        """The block that Joomla writes for the module NUMBER, with its default settings, in the language TAG."""
        if (tag, number) in self.blocks:
            return self.blocks[tag, number]
        layout = self.text("tmpl/default.php")
        start, named = self.head()
        profiles = re.findall(rf"'(\w+)' => Text::_\('({KEY}\w+)'\)", named["profiles"])
        texts = self.script_texts(tag)
        # As json_encode does with JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES.
        encoded = json.dumps(texts, ensure_ascii=False, separators=(",", ":")).replace("\u2028", "\\u2028").replace("\u2029", "\\u2029")
        engine = {"package": self.engine["package"], "version": self.engine["version"], "wasm_sha256": self.engine["wasm"]["sha256"]}
        constant = {"echo $e(json_encode($scanner['texts'], JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES));": escape(encoded),
                    "echo $e($scanner['texts']['idle']);": escape(texts["idle"]),
                    "echo $scanner['showReport'] ? '' : ' hidden';": " hidden",
                    **{f"echo $e($scanner['engine']['{name}']);": escape(value) for name, value in engine.items()}}

        def said(code, option):
            if code in constant:
                return constant[code]
            if found := re.fullmatch(r"echo \$e\(Text::_\('(\w+)'\)\);", code):
                return escape(self.string(tag, found[1]))
            if found := re.fullmatch(r"echo \$e\(\$id \. '([a-z-]+)'\);", code):
                return f"qrcode-barcode-scanner-{number}{found[1]}"
            if option and code in option:
                return option[code]
            raise Refused(f"the layout has an expression that this program does not know: {code}")

        def written(body, option=None):
            """BODY with what each of its expressions writes. An unknown one stops the program."""
            out, at = [], 0
            while found := SCRIPT.search(body, at):
                out.append(body[at:found.start()])
                code, at = found[1], found.end()
                closing = {"foreach ($profiles as $value => $label) :": "endforeach;", "if ($scanner['showCredit']) :": "endif;"}.get(code)
                if not closing:
                    out.append(said(code, option))
                    continue
                end = next((other for other in SCRIPT.finditer(body, at) if other[1] == closing), None)
                if not end:
                    raise Refused(f"the layout opens `{code}` and never closes it")
                if closing == "endforeach;":  # the credit line, the other block, is off in a new module
                    out += [written(body[at:end.start()], {
                        "echo $e($value);": escape(value), "echo $e($label);": escape(self.string(tag, key)),
                        "echo $value === $scanner['profile'] ? ' selected' : '';": " selected" if value == "full" else ""})
                        for value, key in profiles]
                at = end.end()
            return "".join([*out, body[at:]])

        block = written(layout[start:])
        if "<?" in block or not block.startswith('<div class="qrbs" data-qrbs-root'):
            raise Refused("the layout is not one block that this program can write")
        self.blocks[tag, number] = block
        return block


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    commands = parser.add_subparsers(dest="command", required=True)
    one = commands.add_parser("download", help=f"fetch the package that {UPDATES} names")
    one.add_argument("--out", required=True)
    two = commands.add_parser("markup", help="print what a Joomla page holds of the module")
    two.add_argument("--module", required=True, help="the package, a ZIP")
    two.add_argument("--language", default=ENGLISH)
    two.add_argument("--id", type=int, default=1, help="the number Joomla gave the module")
    args = parser.parse_args()
    try:
        if args.command == "download":
            release = published((ROOT / UPDATES).read_text(encoding="utf-8"))
            with urllib.request.urlopen(urllib.request.Request(release["url"], headers={"User-Agent": NAME}), timeout=60) as response:
                package = response.read(LARGEST)
            Module(package, release)
            pathlib.Path(args.out).write_bytes(package)
            print(f"ok    the module {release['version']}, {len(package)} bytes, sha256 {release['sha256']}")
        else:
            module = Module(pathlib.Path(args.module).read_bytes())
            print(json.dumps({"version": module.version, "tags": module.tags(), "markup": module.markup(args.language, args.id)}, ensure_ascii=False))
    except (Refused, OSError) as error:
        print(f"{NAME}: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
